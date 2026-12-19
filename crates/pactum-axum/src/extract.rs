use std::any::{Any, TypeId};
use std::marker::PhantomData;

use axum::body::to_bytes;
use axum::extract::rejection::RawPathParamsRejection;
use axum::extract::{FromRef, FromRequest, FromRequestParts, RawPathParams, Request};
use axum::http::request::Parts;
use axum::http::HeaderMap;
use pactum_annotations::{AsyncValidate, Normalize, ScopedValidate, Validate};
use pactum_core::{
    decode, decode_async_in, decode_scoped, validate_model, validate_model_async_in,
    validate_model_scoped, Error, Format, Operation, DEFAULT_MAX_FRAME_BYTES,
};
use serde::de::{self, DeserializeOwned, DeserializeSeed, MapAccess, SeqAccess, Visitor};

use crate::error::PactumError;
use crate::format::{parse_request_content_type, response_format};

fn read_body_error(limit: usize, err: axum::Error) -> PactumError {
    let msg = err.to_string();
    if msg.to_ascii_lowercase().contains("length limit exceeded") {
        PactumError::from(Error::FrameTooLarge {
            reason: "request body exceeds maximum allowed size".to_string(),
            max_frame_bytes: limit as u64,
            actual_bytes: (limit as u64).saturating_add(1),
        })
    } else {
        PactumError::from(Error::Codec { reason: msg })
    }
}

/// Extract, decode (JSON or MessagePack), normalize, and validate a request body `T`.
///
/// Strictly validates `Content-Type` and rejects missing or unsupported media types with
/// `415 Unsupported Media Type`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pactum<T, const MAX_BYTES: usize = DEFAULT_MAX_FRAME_BYTES>(pub T);

impl<S, T, const MAX_BYTES: usize> FromRequest<S> for Pactum<T, MAX_BYTES>
where
    S: Send + Sync,
    T: DeserializeOwned + Normalize + Validate,
{
    type Rejection = PactumError;

    async fn from_request(req: Request, _state: &S) -> Result<Self, Self::Rejection> {
        let resp_fmt = response_format(req.headers());
        let req_fmt = parse_request_content_type(req.headers())
            .map_err(|err| err.with_format(resp_fmt))?;
        let bytes = to_bytes(req.into_body(), MAX_BYTES)
            .await
            .map_err(|err| read_body_error(MAX_BYTES, err).with_format(resp_fmt))?;
        let value = decode::<T>(&bytes, req_fmt, MAX_BYTES)
            .map_err(|err| PactumError::from(err).with_format(resp_fmt))?;
        Ok(Self(value))
    }
}

/// Extract, decode, normalize, and validate a request body `T` in a Pactum `Scope` (e.g. `pactum::Server`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PactumScoped<Scope, T, const MAX_BYTES: usize = DEFAULT_MAX_FRAME_BYTES>(
    pub T,
    pub PhantomData<fn() -> Scope>,
);

impl<Scope, T, const MAX_BYTES: usize> PactumScoped<Scope, T, MAX_BYTES> {
    /// Unwrap the validated inner value.
    #[must_use]
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<S, Scope, T, const MAX_BYTES: usize> FromRequest<S> for PactumScoped<Scope, T, MAX_BYTES>
where
    S: Send + Sync,
    T: DeserializeOwned + Normalize + ScopedValidate<Scope>,
{
    type Rejection = PactumError;

    async fn from_request(req: Request, _state: &S) -> Result<Self, Self::Rejection> {
        let resp_fmt = response_format(req.headers());
        let req_fmt = parse_request_content_type(req.headers())
            .map_err(|err| err.with_format(resp_fmt))?;
        let bytes = to_bytes(req.into_body(), MAX_BYTES)
            .await
            .map_err(|err| read_body_error(MAX_BYTES, err).with_format(resp_fmt))?;
        let value = decode_scoped::<Scope, T>(&bytes, req_fmt, MAX_BYTES)
            .map_err(|err| PactumError::from(err).with_format(resp_fmt))?;
        Ok(Self(value, PhantomData))
    }
}

/// Extract, decode, normalize, and run sync + async validation on `T` using resolver `R` from Axum state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PactumAsync<R, Scope, T, const MAX_BYTES: usize = DEFAULT_MAX_FRAME_BYTES>(
    pub T,
    pub PhantomData<fn() -> (R, Scope)>,
);

impl<R, Scope, T, const MAX_BYTES: usize> PactumAsync<R, Scope, T, MAX_BYTES> {
    /// Unwrap the validated inner value.
    #[must_use]
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<S, R, Scope, T, const MAX_BYTES: usize> FromRequest<S> for PactumAsync<R, Scope, T, MAX_BYTES>
where
    S: Send + Sync,
    R: FromRef<S> + Send + Sync,
    T: DeserializeOwned + Normalize + AsyncValidate<R, Scope> + Send,
{
    type Rejection = PactumError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let resp_fmt = response_format(req.headers());
        let req_fmt = parse_request_content_type(req.headers())
            .map_err(|err| err.with_format(resp_fmt))?;
        let bytes = to_bytes(req.into_body(), MAX_BYTES)
            .await
            .map_err(|err| read_body_error(MAX_BYTES, err).with_format(resp_fmt))?;
        let resolver = R::from_ref(state);
        let value = decode_async_in::<Scope, T, R>(&bytes, req_fmt, MAX_BYTES, &resolver)
            .await
            .map_err(|err| PactumError::from(err).with_format(resp_fmt))?;
        Ok(Self(value, PhantomData))
    }
}

async fn extract_raw_path<S, T>(parts: &mut Parts, state: &S, resp_fmt: Format) -> Result<T, PactumError>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    let raw = RawPathParams::from_request_parts(parts, state)
        .await
        .map_err(|err| match err {
            RawPathParamsRejection::InvalidUtf8InPathParam(inner) => {
                PactumError::bad_request("CODEC", inner.body_text()).with_format(resp_fmt)
            }
            RawPathParamsRejection::MissingPathParams(_) => {
                PactumError::internal("internal server error").with_format(resp_fmt)
            }
            _ => PactumError::internal("internal server error").with_format(resp_fmt),
        })?;
    let pairs: Vec<(String, String)> = raw
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    deserialize_path_params::<T>(&pairs)
        .map_err(|err| PactumError::bad_request("CODEC", err).with_format(resp_fmt))
}

/// Extract, normalize, and validate URL path parameters into a Pactum `Model`.
///
/// Matches exact keys first and falls back to normalized identifier matching (e.g. `{org_id}`
/// matches `#[serde(rename_all = "camelCase")]` `orgId`) for parity with OpenAPI and `pactum-client`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PactumPath<T>(pub T);

impl<S, T> FromRequestParts<S> for PactumPath<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Normalize + Validate + Send,
{
    type Rejection = PactumError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let resp_fmt = response_format(&parts.headers);
        let raw = extract_raw_path::<S, T>(parts, state, resp_fmt).await?;
        let value = validate_model(raw)
            .map_err(|err| PactumError::from(err).with_format(resp_fmt))?;
        Ok(Self(value))
    }
}

/// Extract, normalize, and validate URL query parameters into a Pactum `Model`.
///
/// Supports repeated query keys (`?tags=rust&tags=axum`) for `Vec<T>` and `Option<Vec<T>>` fields
/// in parity with `pactum-client` and OpenAPI 3.1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PactumQuery<T>(pub T);

impl<S, T> FromRequestParts<S> for PactumQuery<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Normalize + Validate,
{
    type Rejection = PactumError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let resp_fmt = response_format(&parts.headers);
        let raw = deserialize_query::<T>(parts.uri.query().unwrap_or(""))
            .map_err(|err| PactumError::bad_request("CODEC", err).with_format(resp_fmt))?;
        let value = validate_model(raw)
            .map_err(|err| PactumError::from(err).with_format(resp_fmt))?;
        Ok(Self(value))
    }
}

/// Extract, normalize, and validate HTTP request headers into a Pactum `Model` (case-insensitive keys).
///
/// Supports multi-value headers (`Vec<T>` / `Option<Vec<T>>`) as well as scalar header fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PactumHeaders<T>(pub T);

impl<S, T> FromRequestParts<S> for PactumHeaders<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Normalize + Validate,
{
    type Rejection = PactumError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let resp_fmt = response_format(&parts.headers);
        let raw = deserialize_headers::<T>(&parts.headers)
            .map_err(|err| PactumError::bad_request("CODEC", err).with_format(resp_fmt))?;
        let value = validate_model(raw)
            .map_err(|err| PactumError::from(err).with_format(resp_fmt))?;
        Ok(Self(value))
    }
}

/// Typed, validated input bundle for a compile-time [`Operation`] `Op`.
///
/// Runs shared synchronous [`Validate`] rules only. For models with `server(...)` scoped rules,
/// use [`OpInputScoped`]; for models with `resolve(...)` async checks, use [`OpInputAsync`].
///
/// Any omitted clause (`Body = ()`, `Params = ()`, `Query = ()`, `Headers = ()`) is skipped with
/// zero parsing overhead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpInput<Op: Operation> {
    pub body: Op::Body,
    pub params: Op::Params,
    pub query: Op::Query,
    pub headers: Op::Headers,
    pub format: Format,
}

/// Typed, scope-validated input bundle for a compile-time [`Operation`] `Op` (e.g. `Scope = pactum::Server`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpInputScoped<Scope, Op: Operation> {
    pub body: Op::Body,
    pub params: Op::Params,
    pub query: Op::Query,
    pub headers: Op::Headers,
    pub format: Format,
    pub _scope: PhantomData<fn() -> Scope>,
}

/// Typed, async-validated input bundle for a compile-time [`Operation`] `Op` using resolver `R` from Axum state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpInputAsync<R, Scope, Op: Operation> {
    pub body: Op::Body,
    pub params: Op::Params,
    pub query: Op::Query,
    pub headers: Op::Headers,
    pub format: Format,
    pub _marker: PhantomData<fn() -> (R, Scope)>,
}

fn try_unit<T: 'static>() -> Option<T> {
    if TypeId::of::<T>() == TypeId::of::<()>() {
        let mut slot: Option<()> = Some(());
        let any_slot: &mut dyn Any = &mut slot;
        return any_slot
            .downcast_mut::<Option<T>>()
            .and_then(Option::take);
    }
    None
}

impl<S, Op> FromRequest<S> for OpInput<Op>
where
    S: Send + Sync,
    Op: Operation + 'static,
    Op::Body: DeserializeOwned + Normalize + Validate + Send + 'static,
    Op::Params: DeserializeOwned + Normalize + Validate + Send + 'static,
    Op::Query: DeserializeOwned + Normalize + Validate + Send + 'static,
    Op::Headers: DeserializeOwned + Normalize + Validate + Send + 'static,
{
    type Rejection = PactumError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let (mut parts, body) = req.into_parts();
        let resp_fmt = response_format(&parts.headers);

        let params = if let Some(unit) = try_unit::<Op::Params>() {
            unit
        } else {
            PactumPath::<Op::Params>::from_request_parts(&mut parts, state)
                .await?
                .0
        };

        let query = if let Some(unit) = try_unit::<Op::Query>() {
            unit
        } else {
            PactumQuery::<Op::Query>::from_request_parts(&mut parts, state)
                .await?
                .0
        };

        let headers = if let Some(unit) = try_unit::<Op::Headers>() {
            unit
        } else {
            PactumHeaders::<Op::Headers>::from_request_parts(&mut parts, state)
                .await?
                .0
        };

        let body_val = if let Some(unit) = try_unit::<Op::Body>() {
            unit
        } else {
            let req_fmt = parse_request_content_type(&parts.headers)
                .map_err(|err| err.with_format(resp_fmt))?;
            let bytes = to_bytes(body, Op::MAX_FRAME_BYTES)
                .await
                .map_err(|err| read_body_error(Op::MAX_FRAME_BYTES, err).with_format(resp_fmt))?;
            decode::<Op::Body>(&bytes, req_fmt, Op::MAX_FRAME_BYTES)
                .map_err(|err| PactumError::from(err).with_format(resp_fmt))?
        };

        Ok(Self {
            body: body_val,
            params,
            query,
            headers,
            format: resp_fmt,
        })
    }
}

impl<S, Scope, Op> FromRequest<S> for OpInputScoped<Scope, Op>
where
    S: Send + Sync,
    Op: Operation + 'static,
    Op::Body: DeserializeOwned + Normalize + ScopedValidate<Scope> + Send + 'static,
    Op::Params: DeserializeOwned + Normalize + ScopedValidate<Scope> + Send + 'static,
    Op::Query: DeserializeOwned + Normalize + ScopedValidate<Scope> + Send + 'static,
    Op::Headers: DeserializeOwned + Normalize + ScopedValidate<Scope> + Send + 'static,
{
    type Rejection = PactumError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let (mut parts, body) = req.into_parts();
        let resp_fmt = response_format(&parts.headers);

        let params = if let Some(unit) = try_unit::<Op::Params>() {
            unit
        } else {
            let raw = extract_raw_path::<S, Op::Params>(&mut parts, state, resp_fmt).await?;
            validate_model_scoped::<Scope, _>(raw)
                .map_err(|err| PactumError::from(err).with_format(resp_fmt))?
        };

        let query = if let Some(unit) = try_unit::<Op::Query>() {
            unit
        } else {
            let raw = deserialize_query::<Op::Query>(parts.uri.query().unwrap_or(""))
                .map_err(|err| PactumError::bad_request("CODEC", err).with_format(resp_fmt))?;
            validate_model_scoped::<Scope, _>(raw)
                .map_err(|err| PactumError::from(err).with_format(resp_fmt))?
        };

        let headers = if let Some(unit) = try_unit::<Op::Headers>() {
            unit
        } else {
            let raw = deserialize_headers::<Op::Headers>(&parts.headers)
                .map_err(|err| PactumError::bad_request("CODEC", err).with_format(resp_fmt))?;
            validate_model_scoped::<Scope, _>(raw)
                .map_err(|err| PactumError::from(err).with_format(resp_fmt))?
        };

        let body_val = if let Some(unit) = try_unit::<Op::Body>() {
            unit
        } else {
            let req_fmt = parse_request_content_type(&parts.headers)
                .map_err(|err| err.with_format(resp_fmt))?;
            let bytes = to_bytes(body, Op::MAX_FRAME_BYTES)
                .await
                .map_err(|err| read_body_error(Op::MAX_FRAME_BYTES, err).with_format(resp_fmt))?;
            decode_scoped::<Scope, Op::Body>(&bytes, req_fmt, Op::MAX_FRAME_BYTES)
                .map_err(|err| PactumError::from(err).with_format(resp_fmt))?
        };

        Ok(Self {
            body: body_val,
            params,
            query,
            headers,
            format: resp_fmt,
            _scope: PhantomData,
        })
    }
}

impl<S, R, Scope, Op> FromRequest<S> for OpInputAsync<R, Scope, Op>
where
    S: Send + Sync,
    R: FromRef<S> + Send + Sync,
    Op: Operation + 'static,
    Op::Body: DeserializeOwned + Normalize + AsyncValidate<R, Scope> + Send + Sync + 'static,
    Op::Params: DeserializeOwned + Normalize + AsyncValidate<R, Scope> + Send + Sync + 'static,
    Op::Query: DeserializeOwned + Normalize + AsyncValidate<R, Scope> + Send + Sync + 'static,
    Op::Headers: DeserializeOwned + Normalize + AsyncValidate<R, Scope> + Send + Sync + 'static,
{
    type Rejection = PactumError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let (mut parts, body) = req.into_parts();
        let resp_fmt = response_format(&parts.headers);
        let resolver = R::from_ref(state);

        let params = if let Some(unit) = try_unit::<Op::Params>() {
            unit
        } else {
            let raw = extract_raw_path::<S, Op::Params>(&mut parts, state, resp_fmt).await?;
            validate_model_async_in::<Scope, _, R>(raw, &resolver)
                .await
                .map_err(|err| PactumError::from(err).with_format(resp_fmt))?
        };

        let query = if let Some(unit) = try_unit::<Op::Query>() {
            unit
        } else {
            let raw = deserialize_query::<Op::Query>(parts.uri.query().unwrap_or(""))
                .map_err(|err| PactumError::bad_request("CODEC", err).with_format(resp_fmt))?;
            validate_model_async_in::<Scope, _, R>(raw, &resolver)
                .await
                .map_err(|err| PactumError::from(err).with_format(resp_fmt))?
        };

        let headers = if let Some(unit) = try_unit::<Op::Headers>() {
            unit
        } else {
            let raw = deserialize_headers::<Op::Headers>(&parts.headers)
                .map_err(|err| PactumError::bad_request("CODEC", err).with_format(resp_fmt))?;
            validate_model_async_in::<Scope, _, R>(raw, &resolver)
                .await
                .map_err(|err| PactumError::from(err).with_format(resp_fmt))?
        };

        let body_val = if let Some(unit) = try_unit::<Op::Body>() {
            unit
        } else {
            let req_fmt = parse_request_content_type(&parts.headers)
                .map_err(|err| err.with_format(resp_fmt))?;
            let bytes = to_bytes(body, Op::MAX_FRAME_BYTES)
                .await
                .map_err(|err| read_body_error(Op::MAX_FRAME_BYTES, err).with_format(resp_fmt))?;
            decode_async_in::<Scope, Op::Body, R>(&bytes, req_fmt, Op::MAX_FRAME_BYTES, &resolver)
                .await
                .map_err(|err| PactumError::from(err).with_format(resp_fmt))?
        };

        Ok(Self {
            body: body_val,
            params,
            query,
            headers,
            format: resp_fmt,
            _marker: PhantomData,
        })
    }
}

// --- Shared flat scalar / multi-value serde Deserializers ---

#[derive(Debug)]
struct FlatDeError(String);

impl std::fmt::Display for FlatDeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FlatDeError {}

impl de::Error for FlatDeError {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Self(msg.to_string())
    }
}

struct ScalarValueDeserializer(String);

macro_rules! parse_flat_int {
    ($method:ident, $visit:ident, $ty:ty) => {
        fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
            let parsed: $ty = self
                .0
                .trim()
                .parse()
                .map_err(|err| FlatDeError(format!("invalid value `{}`: {err}", self.0)))?;
            visitor.$visit(parsed)
        }
    };
}

macro_rules! parse_flat_float {
    ($method:ident, $visit:ident, $ty:ty) => {
        fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
            let parsed: $ty = self
                .0
                .trim()
                .parse()
                .map_err(|err| FlatDeError(format!("invalid value `{}`: {err}", self.0)))?;
            if !parsed.is_finite() {
                return Err(FlatDeError(format!(
                    "non-finite float value `{}` is not allowed",
                    self.0
                )));
            }
            visitor.$visit(parsed)
        }
    };
}

impl<'de> de::Deserializer<'de> for ScalarValueDeserializer {
    type Error = FlatDeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_string(self.0)
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_some(self)
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_char<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let mut chars = self.0.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => visitor.visit_char(c),
            _ => Err(FlatDeError(format!(
                "expected single character, got `{}`",
                self.0
            ))),
        }
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_enum(de::value::StringDeserializer::<FlatDeError>::new(self.0))
    }

    parse_flat_int!(deserialize_bool, visit_bool, bool);
    parse_flat_int!(deserialize_i8, visit_i8, i8);
    parse_flat_int!(deserialize_i16, visit_i16, i16);
    parse_flat_int!(deserialize_i32, visit_i32, i32);
    parse_flat_int!(deserialize_i64, visit_i64, i64);
    parse_flat_int!(deserialize_i128, visit_i128, i128);
    parse_flat_int!(deserialize_u8, visit_u8, u8);
    parse_flat_int!(deserialize_u16, visit_u16, u16);
    parse_flat_int!(deserialize_u32, visit_u32, u32);
    parse_flat_int!(deserialize_u64, visit_u64, u64);
    parse_flat_int!(deserialize_u128, visit_u128, u128);
    parse_flat_float!(deserialize_f32, visit_f32, f32);
    parse_flat_float!(deserialize_f64, visit_f64, f64);

    serde::forward_to_deserialize_any! {
        str string bytes byte_buf unit unit_struct seq tuple tuple_struct
        map struct identifier ignored_any
    }
}

struct MultiValueDeserializer(Vec<String>);

impl MultiValueDeserializer {
    fn into_last_scalar(mut self) -> Result<ScalarValueDeserializer, FlatDeError> {
        self.0
            .pop()
            .map(ScalarValueDeserializer)
            .ok_or_else(|| FlatDeError("missing value".to_string()))
    }
}

struct VecStringSeqAccess(std::vec::IntoIter<String>);

impl<'de> SeqAccess<'de> for VecStringSeqAccess {
    type Error = FlatDeError;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Self::Error> {
        match self.0.next() {
            Some(v) => seed.deserialize(ScalarValueDeserializer(v)).map(Some),
            None => Ok(None),
        }
    }
}

macro_rules! delegate_multi_scalar {
    ($method:ident) => {
        fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
            self.into_last_scalar()?.$method(visitor)
        }
    };
}

impl<'de> de::Deserializer<'de> for MultiValueDeserializer {
    type Error = FlatDeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        if self.0.len() == 1 {
            self.into_last_scalar()?.deserialize_any(visitor)
        } else {
            self.deserialize_seq(visitor)
        }
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_seq(VecStringSeqAccess(self.0.into_iter()))
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        if self.0.is_empty() {
            visitor.visit_none()
        } else {
            visitor.visit_some(self)
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.into_last_scalar()?
            .deserialize_enum(name, variants, visitor)
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_unit()
    }

    delegate_multi_scalar!(deserialize_bool);
    delegate_multi_scalar!(deserialize_i8);
    delegate_multi_scalar!(deserialize_i16);
    delegate_multi_scalar!(deserialize_i32);
    delegate_multi_scalar!(deserialize_i64);
    delegate_multi_scalar!(deserialize_i128);
    delegate_multi_scalar!(deserialize_u8);
    delegate_multi_scalar!(deserialize_u16);
    delegate_multi_scalar!(deserialize_u32);
    delegate_multi_scalar!(deserialize_u64);
    delegate_multi_scalar!(deserialize_u128);
    delegate_multi_scalar!(deserialize_f32);
    delegate_multi_scalar!(deserialize_f64);
    delegate_multi_scalar!(deserialize_char);
    delegate_multi_scalar!(deserialize_str);
    delegate_multi_scalar!(deserialize_string);

    serde::forward_to_deserialize_any! {
        bytes byte_buf unit unit_struct tuple tuple_struct map struct identifier
    }
}

// --- Repeated-key URL query Deserializer ---

fn decode_hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn percent_decode_form(input: &str) -> Result<String, String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' => {
                if i + 2 >= bytes.len() {
                    return Err(format!("truncated percent-encoding in query `{input}`"));
                }
                let hi = decode_hex_nibble(bytes[i + 1]).ok_or_else(|| {
                    format!("invalid percent-encoding in query `{input}`")
                })?;
                let lo = decode_hex_nibble(bytes[i + 2]).ok_or_else(|| {
                    format!("invalid percent-encoding in query `{input}`")
                })?;
                out.push((hi << 4) | lo);
                i += 3;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| format!("invalid UTF-8 in query `{input}`"))
}

fn parse_query_pairs(raw: &str) -> Result<Vec<(String, Vec<String>)>, String> {
    let mut grouped: Vec<(String, Vec<String>)> = Vec::new();
    for segment in raw.split('&') {
        if segment.is_empty() {
            continue;
        }
        let (k_raw, v_raw) = match segment.split_once('=') {
            Some((k, v)) => (k, v),
            None => (segment, ""),
        };
        let key = percent_decode_form(k_raw)?;
        let val = percent_decode_form(v_raw)?;
        if let Some((_, vals)) = grouped.iter_mut().find(|(k, _)| *k == key) {
            vals.push(val);
        } else {
            grouped.push((key, vec![val]));
        }
    }
    Ok(grouped)
}

pub(crate) fn deserialize_query<T: DeserializeOwned>(raw: &str) -> Result<T, String> {
    let pairs = parse_query_pairs(raw)?;
    T::deserialize(QueryMapDeserializer { pairs }).map_err(|e| e.0)
}

struct QueryMapDeserializer {
    pairs: Vec<(String, Vec<String>)>,
}

impl<'de> de::Deserializer<'de> for QueryMapDeserializer {
    type Error = FlatDeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_map(QueryMapAccess {
            iter: self.pairs.into_iter(),
            pending: None,
        })
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_newtype_struct(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct seq tuple tuple_struct map struct
        enum identifier ignored_any
    }
}

struct QueryMapAccess {
    iter: std::vec::IntoIter<(String, Vec<String>)>,
    pending: Option<Vec<String>>,
}

impl<'de> MapAccess<'de> for QueryMapAccess {
    type Error = FlatDeError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        if let Some((key, vals)) = self.iter.next() {
            self.pending = Some(vals);
            seed.deserialize(ScalarValueDeserializer(key)).map(Some)
        } else {
            Ok(None)
        }
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        let vals = self
            .pending
            .take()
            .ok_or_else(|| FlatDeError("missing query value".to_string()))?;
        seed.deserialize(MultiValueDeserializer(vals))
    }
}

// --- Normalized PathParams Deserializer ---

fn normalize_param_ident(name: &str) -> String {
    name.chars()
        .filter(|c| *c != '_')
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

pub(crate) fn deserialize_path_params<T: DeserializeOwned>(
    params: &[(String, String)],
) -> Result<T, String> {
    T::deserialize(PathParamsDeserializer { params }).map_err(|e| e.0)
}

struct PathParamsDeserializer<'a> {
    params: &'a [(String, String)],
}

impl<'a> PathParamsDeserializer<'a> {
    fn single_value(self) -> Result<ScalarValueDeserializer, FlatDeError> {
        if self.params.len() == 1 {
            Ok(ScalarValueDeserializer(self.params[0].1.clone()))
        } else {
            Err(FlatDeError(format!(
                "expected 1 path parameter, found {}",
                self.params.len()
            )))
        }
    }
}

macro_rules! delegate_single_path_scalar {
    ($method:ident) => {
        fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
            self.single_value()?.$method(visitor)
        }
    };
}

impl<'de, 'a> de::Deserializer<'de> for PathParamsDeserializer<'a> {
    type Error = FlatDeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_map(RawPathMapAccess {
            iter: self.params.iter(),
            pending: None,
        })
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_map(StructPathMapAccess {
            params: self.params,
            fields,
            idx: 0,
            pending: None,
        })
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        if self.params.is_empty() {
            visitor.visit_none()
        } else {
            visitor.visit_some(self)
        }
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.single_value()?
            .deserialize_enum(name, variants, visitor)
    }

    delegate_single_path_scalar!(deserialize_bool);
    delegate_single_path_scalar!(deserialize_i8);
    delegate_single_path_scalar!(deserialize_i16);
    delegate_single_path_scalar!(deserialize_i32);
    delegate_single_path_scalar!(deserialize_i64);
    delegate_single_path_scalar!(deserialize_i128);
    delegate_single_path_scalar!(deserialize_u8);
    delegate_single_path_scalar!(deserialize_u16);
    delegate_single_path_scalar!(deserialize_u32);
    delegate_single_path_scalar!(deserialize_u64);
    delegate_single_path_scalar!(deserialize_u128);
    delegate_single_path_scalar!(deserialize_f32);
    delegate_single_path_scalar!(deserialize_f64);
    delegate_single_path_scalar!(deserialize_char);
    delegate_single_path_scalar!(deserialize_str);
    delegate_single_path_scalar!(deserialize_string);

    serde::forward_to_deserialize_any! {
        bytes byte_buf unit unit_struct seq tuple tuple_struct map identifier ignored_any
    }
}

struct StructPathMapAccess<'a> {
    params: &'a [(String, String)],
    fields: &'static [&'static str],
    idx: usize,
    pending: Option<String>,
}

impl<'de, 'a> MapAccess<'de> for StructPathMapAccess<'a> {
    type Error = FlatDeError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        while self.idx < self.fields.len() {
            let field = self.fields[self.idx];
            self.idx += 1;

            if let Some((_, val)) = self.params.iter().find(|(k, _)| k == field) {
                self.pending = Some(val.clone());
                return seed
                    .deserialize(ScalarValueDeserializer(field.to_string()))
                    .map(Some);
            }

            let target = normalize_param_ident(field);
            let mut matches = self
                .params
                .iter()
                .filter(|(k, _)| normalize_param_ident(k) == target);
            if let Some((_, val)) = matches.next() {
                if matches.next().is_none() {
                    self.pending = Some(val.clone());
                    return seed
                        .deserialize(ScalarValueDeserializer(field.to_string()))
                        .map(Some);
                }
            }
        }
        Ok(None)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        let val = self
            .pending
            .take()
            .ok_or_else(|| FlatDeError("missing path parameter value".to_string()))?;
        seed.deserialize(ScalarValueDeserializer(val))
    }
}

struct RawPathMapAccess<'a> {
    iter: std::slice::Iter<'a, (String, String)>,
    pending: Option<String>,
}

impl<'de, 'a> MapAccess<'de> for RawPathMapAccess<'a> {
    type Error = FlatDeError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        if let Some((k, v)) = self.iter.next() {
            self.pending = Some(v.clone());
            seed.deserialize(ScalarValueDeserializer(k.clone()))
                .map(Some)
        } else {
            Ok(None)
        }
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        let val = self
            .pending
            .take()
            .ok_or_else(|| FlatDeError("missing path parameter value".to_string()))?;
        seed.deserialize(ScalarValueDeserializer(val))
    }
}

// --- Case-insensitive HeaderMap serde Deserializer ---

pub(crate) fn deserialize_headers<T: DeserializeOwned>(headers: &HeaderMap) -> Result<T, String> {
    T::deserialize(HeaderMapDeserializer { headers }).map_err(|e| e.0)
}

struct HeaderMapDeserializer<'a> {
    headers: &'a HeaderMap,
}

impl<'de, 'a> de::Deserializer<'de> for HeaderMapDeserializer<'a> {
    type Error = FlatDeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let mut grouped: Vec<(String, Vec<String>)> = Vec::new();
        for (name, val) in self.headers.iter() {
            // Skip unrelated non-ASCII headers in flat/map mode so they cannot abort valid requests.
            let Ok(text) = val.to_str() else {
                continue;
            };
            let key = name.as_str();
            if let Some((_, vals)) = grouped.iter_mut().find(|(k, _)| k == key) {
                vals.push(text.to_string());
            } else {
                grouped.push((key.to_string(), vec![text.to_string()]));
            }
        }
        visitor.visit_map(QueryMapAccess {
            iter: grouped.into_iter(),
            pending: None,
        })
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_map(StructHeadersMapAccess {
            headers: self.headers,
            fields,
            idx: 0,
            pending: None,
        })
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_newtype_struct(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct seq tuple tuple_struct map enum
        identifier ignored_any
    }
}

struct StructHeadersMapAccess<'a> {
    headers: &'a HeaderMap,
    fields: &'static [&'static str],
    idx: usize,
    pending: Option<Vec<String>>,
}

impl<'de, 'a> MapAccess<'de> for StructHeadersMapAccess<'a> {
    type Error = FlatDeError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        while self.idx < self.fields.len() {
            let field = self.fields[self.idx];
            self.idx += 1;
            // `HeaderMap::get_all` is ASCII case-insensitive and preserves multi-value headers.
            let mut vals = Vec::new();
            for val in self.headers.get_all(field) {
                let text = val
                    .to_str()
                    .map_err(|_| {
                        FlatDeError(format!("header `{field}` is not valid visible ASCII"))
                    })?
                    .to_string();
                vals.push(text);
            }
            if !vals.is_empty() {
                self.pending = Some(vals);
                return seed
                    .deserialize(ScalarValueDeserializer(field.to_string()))
                    .map(Some);
            }
        }
        Ok(None)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        let vals = self
            .pending
            .take()
            .ok_or_else(|| FlatDeError("missing header value".to_string()))?;
        seed.deserialize(MultiValueDeserializer(vals))
    }
}
