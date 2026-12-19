use std::any::{Any, TypeId};
use std::marker::PhantomData;

use axum::body::to_bytes;
use axum::extract::{FromRef, FromRequest, FromRequestParts, Path, Query, Request};
use axum::http::request::Parts;
use axum::http::HeaderMap;
use pactum_annotations::{AsyncValidate, Normalize, ScopedValidate, Validate};
use pactum_core::{
    decode, decode_async_in, decode_scoped, validate_model, Error, Format, Operation,
    DEFAULT_MAX_FRAME_BYTES,
};
use serde::de::{self, DeserializeOwned, DeserializeSeed, MapAccess, Visitor};

use crate::error::PactumError;
use crate::format::{request_format, response_format};

fn read_body_error(limit: usize, err: axum::Error) -> PactumError {
    let msg = err.to_string();
    if msg.to_ascii_lowercase().contains("length limit exceeded") {
        PactumError::from(Error::FrameTooLarge {
            reason: format!("request body exceeds limit of {limit} bytes"),
            max_frame_bytes: limit as u64,
            actual_bytes: (limit as u64).saturating_add(1),
        })
    } else {
        PactumError::from(Error::Codec { reason: msg })
    }
}

/// Extract, decode (JSON or MessagePack), normalize, and validate a request body `T`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pactum<T, const MAX_BYTES: usize = DEFAULT_MAX_FRAME_BYTES>(pub T);

impl<S, T, const MAX_BYTES: usize> FromRequest<S> for Pactum<T, MAX_BYTES>
where
    S: Send + Sync,
    T: DeserializeOwned + Normalize + Validate,
{
    type Rejection = PactumError;

    async fn from_request(req: Request, _state: &S) -> Result<Self, Self::Rejection> {
        let req_fmt = request_format(req.headers());
        let resp_fmt = response_format(req.headers());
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
        let req_fmt = request_format(req.headers());
        let resp_fmt = response_format(req.headers());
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
        let req_fmt = request_format(req.headers());
        let resp_fmt = response_format(req.headers());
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

/// Extract, normalize, and validate URL path parameters into a Pactum `Model`.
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
        let Path(raw) = Path::<T>::from_request_parts(parts, state)
            .await
            .map_err(|err| PactumError::bad_request("CODEC", err.body_text()).with_format(resp_fmt))?;
        let value = validate_model(raw)
            .map_err(|err| PactumError::from(err).with_format(resp_fmt))?;
        Ok(Self(value))
    }
}

/// Extract, normalize, and validate URL query parameters into a Pactum `Model`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PactumQuery<T>(pub T);

impl<S, T> FromRequestParts<S> for PactumQuery<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Normalize + Validate,
{
    type Rejection = PactumError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let resp_fmt = response_format(&parts.headers);
        let Query(raw) = Query::<T>::from_request_parts(parts, state)
            .await
            .map_err(|err| PactumError::bad_request("CODEC", err.body_text()).with_format(resp_fmt))?;
        let value = validate_model(raw)
            .map_err(|err| PactumError::from(err).with_format(resp_fmt))?;
        Ok(Self(value))
    }
}

/// Extract, normalize, and validate HTTP request headers into a Pactum `Model` (case-insensitive keys).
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
        let req_fmt = request_format(&parts.headers);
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

// --- Case-insensitive HeaderMap serde Deserializer ---

#[derive(Debug)]
struct HeaderDeError(String);

impl std::fmt::Display for HeaderDeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for HeaderDeError {}

impl de::Error for HeaderDeError {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Self(msg.to_string())
    }
}

pub(crate) fn deserialize_headers<T: DeserializeOwned>(headers: &HeaderMap) -> Result<T, String> {
    T::deserialize(HeaderMapDeserializer { headers }).map_err(|e| e.0)
}

struct HeaderMapDeserializer<'a> {
    headers: &'a HeaderMap,
}

impl<'de, 'a> de::Deserializer<'de> for HeaderMapDeserializer<'a> {
    type Error = HeaderDeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_map(AllHeadersMapAccess {
            iter: self.headers.iter(),
            pending_value: None,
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
            pending_value: None,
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
    pending_value: Option<String>,
}

impl<'de, 'a> MapAccess<'de> for StructHeadersMapAccess<'a> {
    type Error = HeaderDeError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        while self.idx < self.fields.len() {
            let field = self.fields[self.idx];
            self.idx += 1;
            // `HeaderMap::get` is ASCII case-insensitive.
            if let Some(val) = self.headers.get(field) {
                let text = val
                    .to_str()
                    .map_err(|_| HeaderDeError(format!("header `{field}` is not valid UTF-8")))?
                    .to_string();
                self.pending_value = Some(text);
                return seed
                    .deserialize(HeaderValueDeserializer(field.to_string()))
                    .map(Some);
            }
        }
        Ok(None)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        let val = self
            .pending_value
            .take()
            .ok_or_else(|| HeaderDeError("missing header value".into()))?;
        seed.deserialize(HeaderValueDeserializer(val))
    }
}

struct AllHeadersMapAccess<'a> {
    iter: axum::http::header::Iter<'a, axum::http::HeaderValue>,
    pending_value: Option<String>,
}

impl<'de, 'a> MapAccess<'de> for AllHeadersMapAccess<'a> {
    type Error = HeaderDeError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        if let Some((name, val)) = self.iter.next() {
            let text = val
                .to_str()
                .map_err(|_| HeaderDeError(format!("header `{name}` is not valid UTF-8")))?
                .to_string();
            self.pending_value = Some(text);
            return seed
                .deserialize(HeaderValueDeserializer(name.as_str().to_string()))
                .map(Some);
        }
        Ok(None)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        let val = self
            .pending_value
            .take()
            .ok_or_else(|| HeaderDeError("missing header value".into()))?;
        seed.deserialize(HeaderValueDeserializer(val))
    }
}

struct HeaderValueDeserializer(String);

macro_rules! parse_header_scalar {
    ($method:ident, $visit:ident, $ty:ty) => {
        fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
            let parsed: $ty = self
                .0
                .trim()
                .parse()
                .map_err(|err| HeaderDeError(format!("invalid header value `{}`: {err}", self.0)))?;
            visitor.$visit(parsed)
        }
    };
}

impl<'de> de::Deserializer<'de> for HeaderValueDeserializer {
    type Error = HeaderDeError;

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

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_enum(de::value::StringDeserializer::<HeaderDeError>::new(self.0))
    }

    parse_header_scalar!(deserialize_bool, visit_bool, bool);
    parse_header_scalar!(deserialize_i8, visit_i8, i8);
    parse_header_scalar!(deserialize_i16, visit_i16, i16);
    parse_header_scalar!(deserialize_i32, visit_i32, i32);
    parse_header_scalar!(deserialize_i64, visit_i64, i64);
    parse_header_scalar!(deserialize_i128, visit_i128, i128);
    parse_header_scalar!(deserialize_u8, visit_u8, u8);
    parse_header_scalar!(deserialize_u16, visit_u16, u16);
    parse_header_scalar!(deserialize_u32, visit_u32, u32);
    parse_header_scalar!(deserialize_u64, visit_u64, u64);
    parse_header_scalar!(deserialize_u128, visit_u128, u128);
    parse_header_scalar!(deserialize_f32, visit_f32, f32);
    parse_header_scalar!(deserialize_f64, visit_f64, f64);

    serde::forward_to_deserialize_any! {
        char str string bytes byte_buf unit unit_struct seq tuple tuple_struct
        map struct identifier ignored_any
    }
}
