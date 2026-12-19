//! Transport-free Rust contract primitives & shared pure business logic: annotate, compute, validate, encode, decode.
//!
//! Rust owns annotated models, command invariants, **any pure business logic** shared across
//! surfaces (calculations, state machines, permissions, derived view state, parsers, and validation),
//! and encode/decode. The host owns routing, processing, the database, and tooling.
//!
//! ```rust
//! use pactum::{validate_model, Model};
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Debug, Serialize, Deserialize, Model)]
//! struct Signup {
//!     #[norm(trim, lowercase)]
//!     #[check(email)]
//!     email: String,
//! }
//!
//! let form = Signup { email: "  Alice@Example.COM ".into() };
//! let form = validate_model(form).unwrap();
//! assert_eq!(form.email, "alice@example.com");
//! ```

#[doc(hidden)]
pub use pactum_annotations as __annotations;
#[doc(hidden)]
pub use pactum_annotations::__async_trait;
#[doc(hidden)]
pub use serde as __serde;
#[cfg(feature = "json")]
#[doc(hidden)]
pub use serde_json as __serde_json;

pub use pactum_annotations::{
    alphanumeric, ascii, bool_is_true, check_charset, check_email, check_hex, check_hostname,
    check_ip, check_ipv4, check_ipv6, check_phone_e164, check_phone_locale, check_rfc3339,
    check_semver, check_slug, check_url, check_uuid, check_ymd, clamp_f64, clamp_i64,
    constraint_issue, dial_plan, digits, ends_with, finite_f64, list_len, list_unique,
    list_unique_strings, lowercase, non_empty, non_negative_i64, number_f64, number_i64, one_of,
    positive_i64, prefix_nested, starts_with, string_len, strip_whitespace, timestamp_ms, trim,
    uppercase, AsyncCheckOutcome, AsyncCheckResult, AsyncValidate, AsyncValidationError,
    CheckOutcome, CivilDate, ClampNum, Client, CommandSpec, DescribeModel, DialPlan, FieldIssue,
    FieldSchema, HostError, IntoAsyncError, IntoSyncError, InvariantSpec, LengthUnit, ModelKind,
    ModelSchema, Normalize, NumericValue, ScopedValidate, Server, Validate, ValidationContext,
    VariantSchema, DIAL_PLANS,
};

#[cfg(feature = "json")]
pub use pactum_core::{
    render_agent_tools_json, render_idl_json, render_json_schema, render_openapi_json,
    render_typescript, render_typescript_client, render_typescript_client_with,
    render_typescript_with, RouteBinding, TypeScriptClientOptions, TypeScriptOptions,
    DEFAULT_TS_RUNTIME_IMPORT,
};
pub use pactum_core::{
    decode, decode_async, decode_async_in, decode_async_in_with, decode_async_with, decode_scoped,
    decode_scoped_with, decode_with, encode, encode_scoped, encode_scoped_with, encode_with,
    format_segments, parse_path_template, peek_string_field, peek_string_field_bounded,
    render_owned_segments, render_segments, validate_model, validate_model_async,
    validate_model_async_in, validate_model_async_in_with, validate_model_async_with,
    validate_model_scoped, validate_model_scoped_with, validate_model_with, ClientEnvelope,
    ContractCatalog, Error, Format, Operation, OperationSpec, PactumError, PathSegment,
    PathSegmentMeta, PathStyle, RouteMeta, ServerEnvelope, WireFormat, DEFAULT_MAX_FRAME_BYTES,
    DEFAULT_PEEK_MAX_BYTES,
};

pub use pactum_macros::{
    async_trait, contract, define_rule, describe, export, pactum_rule, Model, PactumExport,
    PactumModel,
};

/// Scaffold UniFFI once in a contract crate and pull in the `wasm2` allocator on `wasm32`.
///
/// The calling crate must depend on `uniffi` (and `uniffi-runtime-wasm` for `wasm32` targets).
#[macro_export]
macro_rules! setup_uniffi {
    () => {
        ::uniffi::setup_scaffolding!();

        #[cfg(target_arch = "wasm32")]
        extern crate uniffi_runtime_wasm as _;

        /// Host-facing codec selector. Converts into [`pactum::Format`].
        #[derive(
            ::core::fmt::Debug, ::core::clone::Clone, ::core::marker::Copy, ::uniffi::Enum,
        )]
        pub enum HostFormat {
            Binary,
            Json,
        }

        impl ::core::convert::From<HostFormat> for $crate::Format {
            fn from(value: HostFormat) -> Self {
                match value {
                    HostFormat::Binary => $crate::Format::Binary,
                    HostFormat::Json => $crate::Format::Json,
                }
            }
        }

        /// One field or cross-field invariant failure exposed over UniFFI.
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::uniffi::Record,
        )]
        pub struct PactumIssue {
            pub field: ::std::string::String,
            pub code: ::std::string::String,
            pub reason: ::std::string::String,
        }

        impl ::core::convert::From<$crate::FieldIssue> for PactumIssue {
            fn from(v: $crate::FieldIssue) -> Self {
                Self {
                    field: v.field,
                    code: v.code,
                    reason: v.reason,
                }
            }
        }

        impl ::core::convert::From<PactumIssue> for $crate::FieldIssue {
            fn from(v: PactumIssue) -> Self {
                Self {
                    field: v.field,
                    code: v.code,
                    reason: v.reason,
                }
            }
        }

        /// Discoverable invariant spec exposed over UniFFI.
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::uniffi::Record,
        )]
        pub struct PactumInvariantSpec {
            pub code: ::std::string::String,
            pub field: ::core::option::Option<::std::string::String>,
            pub kind: ::std::string::String,
            pub detail: ::std::string::String,
            pub scope: ::core::option::Option<::std::string::String>,
        }

        impl ::core::convert::From<$crate::InvariantSpec> for PactumInvariantSpec {
            fn from(v: $crate::InvariantSpec) -> Self {
                Self {
                    code: v.code,
                    field: v.field,
                    kind: v.kind,
                    detail: v.detail,
                    scope: v.scope,
                }
            }
        }

        /// Discoverable field schema exposed over UniFFI.
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::uniffi::Record,
        )]
        pub struct PactumFieldSchema {
            pub name: ::std::string::String,
            pub type_name: ::std::string::String,
            pub optional: bool,
            pub doc: ::core::option::Option<::std::string::String>,
            pub deprecated: bool,
            pub flatten: bool,
            pub normalizers: ::std::vec::Vec<::std::string::String>,
            pub invariants: ::std::vec::Vec<PactumInvariantSpec>,
        }

        impl ::core::convert::From<$crate::FieldSchema> for PactumFieldSchema {
            fn from(v: $crate::FieldSchema) -> Self {
                Self {
                    name: v.name,
                    type_name: v.type_name,
                    optional: v.optional,
                    doc: v.doc,
                    deprecated: v.deprecated,
                    flatten: v.flatten,
                    normalizers: v.normalizers,
                    invariants: v
                        .invariants
                        .into_iter()
                        .map(PactumInvariantSpec::from)
                        .collect(),
                }
            }
        }

        /// Discoverable command entry exposed over UniFFI.
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::uniffi::Record,
        )]
        pub struct PactumCommandSpec {
            pub name: ::std::string::String,
            pub reply: ::std::string::String,
            pub doc: ::core::option::Option<::std::string::String>,
            pub deprecated: bool,
            pub fields: ::std::vec::Vec<PactumFieldSchema>,
            pub invariants: ::std::vec::Vec<PactumInvariantSpec>,
        }

        impl ::core::convert::From<$crate::CommandSpec> for PactumCommandSpec {
            fn from(v: $crate::CommandSpec) -> Self {
                Self {
                    name: v.name,
                    reply: v.reply,
                    doc: v.doc,
                    deprecated: v.deprecated,
                    fields: v
                        .fields
                        .into_iter()
                        .map(PactumFieldSchema::from)
                        .collect(),
                    invariants: v
                        .invariants
                        .into_iter()
                        .map(PactumInvariantSpec::from)
                        .collect(),
                }
            }
        }

        /// Discoverable HTTP-style operation with optional passive route strings exposed over UniFFI.
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::uniffi::Record,
        )]
        pub struct PactumOperationSpec {
            pub name: ::std::string::String,
            pub body: ::core::option::Option<::std::string::String>,
            pub response: ::std::string::String,
            pub method: ::core::option::Option<::std::string::String>,
            pub path: ::core::option::Option<::std::string::String>,
            pub status: ::core::option::Option<u16>,
            pub path_params: ::core::option::Option<::std::string::String>,
            pub query: ::core::option::Option<::std::string::String>,
            pub headers: ::core::option::Option<::std::string::String>,
            pub errors: ::std::vec::Vec<u16>,
            pub doc: ::core::option::Option<::std::string::String>,
            pub deprecated: bool,
        }

        impl ::core::convert::From<$crate::OperationSpec> for PactumOperationSpec {
            fn from(v: $crate::OperationSpec) -> Self {
                Self {
                    name: v.name,
                    body: v.body,
                    response: v.response,
                    method: v.method,
                    path: v.path,
                    status: v.status,
                    path_params: v.path_params,
                    query: v.query,
                    headers: v.headers,
                    errors: v.errors,
                    doc: v.doc,
                    deprecated: v.deprecated,
                }
            }
        }

        /// Syntax preset for rendering parameterized paths and trailing wildcards across routers.
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::marker::Copy,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::uniffi::Enum,
        )]
        pub enum PactumPathStyle {
            Brace,
            BraceStar,
            BraceDots,
            BracePath,
            ColonStar,
            ColonWildcard,
            Angle,
        }

        impl ::core::convert::From<PactumPathStyle> for $crate::PathStyle {
            fn from(value: PactumPathStyle) -> Self {
                match value {
                    PactumPathStyle::Brace => Self::Brace,
                    PactumPathStyle::BraceStar => Self::BraceStar,
                    PactumPathStyle::BraceDots => Self::BraceDots,
                    PactumPathStyle::BracePath => Self::BracePath,
                    PactumPathStyle::ColonStar => Self::ColonStar,
                    PactumPathStyle::ColonWildcard => Self::ColonWildcard,
                    PactumPathStyle::Angle => Self::Angle,
                }
            }
        }

        /// Parsed path segment AST exposed over UniFFI for custom router adapters.
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::uniffi::Enum,
        )]
        pub enum PactumPathSegment {
            Static { value: ::std::string::String },
            Param { name: ::std::string::String },
            Wildcard { name: ::std::string::String },
        }

        impl ::core::convert::From<$crate::PathSegmentMeta> for PactumPathSegment {
            fn from(seg: $crate::PathSegmentMeta) -> Self {
                match seg {
                    $crate::PathSegmentMeta::Static(v) => Self::Static {
                        value: v.to_string(),
                    },
                    $crate::PathSegmentMeta::Param(n) => Self::Param {
                        name: n.to_string(),
                    },
                    $crate::PathSegmentMeta::Wildcard(n) => Self::Wildcard {
                        name: n.to_string(),
                    },
                }
            }
        }

        /// Typed HTTP route descriptor exposed over UniFFI for individual `@ METHOD "/path"` operations.
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::uniffi::Record,
        )]
        pub struct PactumRoute {
            pub name: ::std::string::String,
            pub method: ::std::string::String,
            pub path: ::std::string::String,
            pub pattern: ::std::string::String,
            pub status: u16,
            pub colon_path: ::std::string::String,
            pub segments: ::std::vec::Vec<PactumPathSegment>,
        }

        impl PactumRoute {
            /// Build a `PactumRoute` from static metadata, optionally rendering in a custom [`PathStyle`].
            pub fn from_meta_styled(
                meta: $crate::RouteMeta,
                style: ::core::option::Option<$crate::PathStyle>,
            ) -> Self {
                let (path, pattern) = match style {
                    ::core::option::Option::Some(s) => {
                        let rendered = $crate::render_segments(meta.segments, s);
                        let pat = ::std::format!("{} {}", meta.method, rendered);
                        (rendered, pat)
                    }
                    ::core::option::Option::None => {
                        (meta.path.to_string(), meta.pattern.to_string())
                    }
                };
                Self {
                    name: meta.name.to_string(),
                    method: meta.method.to_string(),
                    path,
                    pattern,
                    status: meta.status,
                    colon_path: meta.colon_path.to_string(),
                    segments: meta
                        .segments
                        .iter()
                        .copied()
                        .map(PactumPathSegment::from)
                        .collect(),
                }
            }
        }

        impl ::core::convert::From<$crate::RouteMeta> for PactumRoute {
            fn from(v: $crate::RouteMeta) -> Self {
                Self::from_meta_styled(v, ::core::option::Option::None)
            }
        }

        /// Rich structured error exposed across UniFFI (preserves machine code and field issues).
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::uniffi::Error,
        )]
        pub enum PactumBindError {
            FrameTooLarge {
                reason: ::std::string::String,
                max_frame_bytes: u64,
                actual_bytes: u64,
            },
            Codec {
                reason: ::std::string::String,
            },
            Invalid {
                code: ::std::string::String,
                reason: ::std::string::String,
                issues: ::std::vec::Vec<PactumIssue>,
            },
            Host {
                code: ::std::string::String,
                reason: ::std::string::String,
            },
        }

        impl ::core::fmt::Display for PactumBindError {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                match self {
                    Self::FrameTooLarge { reason, .. } | Self::Codec { reason } => {
                        ::core::write!(f, "{reason}")
                    }
                    Self::Invalid { code, reason, .. } | Self::Host { code, reason } => {
                        ::core::write!(f, "{code}: {reason}")
                    }
                }
            }
        }

        impl ::std::error::Error for PactumBindError {}

        impl ::core::convert::From<$crate::Error> for PactumBindError {
            fn from(value: $crate::Error) -> Self {
                match value {
                    $crate::Error::FrameTooLarge {
                        reason,
                        max_frame_bytes,
                        actual_bytes,
                    } => Self::FrameTooLarge {
                        reason,
                        max_frame_bytes,
                        actual_bytes,
                    },
                    $crate::Error::Codec { reason } => Self::Codec { reason },
                    $crate::Error::Invalid {
                        code,
                        reason,
                        issues,
                    } => Self::Invalid {
                        code,
                        reason,
                        issues: issues.into_iter().map(PactumIssue::from).collect(),
                    },
                    $crate::Error::Host { code, reason } => Self::Host { code, reason },
                }
            }
        }

        impl ::core::convert::From<PactumBindError> for $crate::Error {
            fn from(value: PactumBindError) -> Self {
                match value {
                    PactumBindError::FrameTooLarge {
                        reason,
                        max_frame_bytes,
                        actual_bytes,
                    } => Self::FrameTooLarge {
                        reason,
                        max_frame_bytes,
                        actual_bytes,
                    },
                    PactumBindError::Codec { reason } => Self::Codec { reason },
                    PactumBindError::Invalid {
                        code,
                        reason,
                        issues,
                    } => Self::Invalid {
                        code,
                        reason,
                        issues: issues.into_iter().map($crate::FieldIssue::from).collect(),
                    },
                    PactumBindError::Host { code, reason } => Self::Host { code, reason },
                }
            }
        }

        impl ::core::convert::From<::uniffi::UnexpectedUniFFICallbackError> for PactumBindError {
            fn from(err: ::uniffi::UnexpectedUniFFICallbackError) -> Self {
                Self::Host {
                    code: "UNEXPECTED_HOST_ERROR".to_string(),
                    reason: err.reason,
                }
            }
        }
    };
}

/// Scaffold NAPI-RS direct JS object conversion helpers in a Node bindings crate.
#[cfg(feature = "json")]
#[macro_export]
macro_rules! setup_napi {
    () => {
        const __PACTUM_MAX_NAPI_DEPTH: usize = 128;

        pub(crate) fn parse_napi_format(name: &str) -> ::napi::Result<$crate::Format> {
            match name {
                "json" => ::core::result::Result::Ok($crate::Format::Json),
                "binary" => ::core::result::Result::Ok($crate::Format::Binary),
                other => ::core::result::Result::Err(::napi::Error::from_reason(::std::format!(
                    "unknown format {other}"
                ))),
            }
        }

        pub(crate) fn pactum_err_to_napi(err: $crate::Error) -> ::napi::Error {
            let payload = $crate::__serde_json::to_string(&err)
                .unwrap_or_else(|_| ::std::format!("[{}] {}", err.code(), err.reason()));
            ::napi::Error::from_reason(payload)
        }

        pub(crate) fn json_to_napi<'env>(
            env: &'env ::napi::Env,
            val: &$crate::__serde_json::Value,
        ) -> ::napi::Result<::napi::bindgen_prelude::Unknown<'env>> {
            json_to_napi_depth(env, val, 0)
        }

        fn json_to_napi_depth<'env>(
            env: &'env ::napi::Env,
            val: &$crate::__serde_json::Value,
            depth: usize,
        ) -> ::napi::Result<::napi::bindgen_prelude::Unknown<'env>> {
            use ::napi::bindgen_prelude::{JsObjectValue as _, Null, Object, ToNapiValue};
            if depth > __PACTUM_MAX_NAPI_DEPTH {
                return ::core::result::Result::Err(::napi::Error::from_reason(
                    "maximum JSON nesting depth exceeded",
                ));
            }
            match val {
                $crate::__serde_json::Value::Null => ToNapiValue::into_unknown(Null, env),
                $crate::__serde_json::Value::Bool(b) => ToNapiValue::into_unknown(*b, env),
                $crate::__serde_json::Value::Number(n) => {
                    if let ::core::option::Option::Some(i) = n.as_i64() {
                        ToNapiValue::into_unknown(i, env)
                    } else {
                        ToNapiValue::into_unknown(n.as_f64().unwrap_or(0.0), env)
                    }
                }
                $crate::__serde_json::Value::String(s) => ToNapiValue::into_unknown(s.as_str(), env),
                $crate::__serde_json::Value::Array(arr) => {
                    let len = u32::try_from(arr.len()).map_err(|_| {
                        ::napi::Error::from_reason("array length exceeds u32::MAX")
                    })?;
                    let mut out = env.create_array(len)?;
                    for (idx, item) in arr.iter().enumerate() {
                        out.set(idx as u32, json_to_napi_depth(env, item, depth + 1)?)?;
                    }
                    ToNapiValue::into_unknown(out, env)
                }
                $crate::__serde_json::Value::Object(map) => {
                    let mut out = Object::new(env)?;
                    for (k, v) in map {
                        out.set_named_property(k, json_to_napi_depth(env, v, depth + 1)?)?;
                    }
                    ToNapiValue::into_unknown(out, env)
                }
            }
        }

        pub(crate) fn napi_to_json(
            env: &::napi::Env,
            val: ::napi::bindgen_prelude::Unknown<'_>,
        ) -> ::napi::Result<$crate::__serde_json::Value> {
            napi_to_json_depth(env, val, 0)
        }

        fn napi_to_json_depth(
            env: &::napi::Env,
            val: ::napi::bindgen_prelude::Unknown<'_>,
            depth: usize,
        ) -> ::napi::Result<$crate::__serde_json::Value> {
            use ::napi::bindgen_prelude::{
                Array, FromNapiValue, JsObjectValue as _, Object, Uint8Array, ValueType,
            };
            use ::napi::JsValue as _;
            if depth > __PACTUM_MAX_NAPI_DEPTH {
                return ::core::result::Result::Err(::napi::Error::from_reason(
                    "maximum JS object nesting depth exceeded (cyclic or deeply nested input)",
                ));
            }
            match val.get_type()? {
                ValueType::Undefined | ValueType::Null => {
                    ::core::result::Result::Ok($crate::__serde_json::Value::Null)
                }
                ValueType::Boolean => {
                    let b: bool = unsafe { FromNapiValue::from_napi_value(env.raw(), val.raw())? };
                    ::core::result::Result::Ok($crate::__serde_json::Value::Bool(b))
                }
                ValueType::Number => {
                    let f: f64 = unsafe { FromNapiValue::from_napi_value(env.raw(), val.raw())? };
                    if !f.is_finite() {
                        return ::core::result::Result::Err(::napi::Error::from_reason(
                            "non-finite JS number (NaN/Infinity) cannot be converted to JSON",
                        ));
                    }
                    const I64_MIN_F64: f64 = -9223372036854775808.0; // -2^63 (exact)
                    const I64_UPPER_EXCL_F64: f64 = 9223372036854775808.0; // +2^63 (exact)
                    const U64_UPPER_EXCL_F64: f64 = 18446744073709551616.0; // +2^64 (exact)
                    if f.fract() == 0.0 && (I64_MIN_F64..I64_UPPER_EXCL_F64).contains(&f) {
                        ::core::result::Result::Ok($crate::__serde_json::Value::Number(
                            (f as i64).into(),
                        ))
                    } else if f.fract() == 0.0 && (0.0..U64_UPPER_EXCL_F64).contains(&f) {
                        ::core::result::Result::Ok($crate::__serde_json::Value::Number(
                            (f as u64).into(),
                        ))
                    } else {
                        let num = $crate::__serde_json::Number::from_f64(f).ok_or_else(|| {
                            ::napi::Error::from_reason("invalid JSON number")
                        })?;
                        ::core::result::Result::Ok($crate::__serde_json::Value::Number(num))
                    }
                }
                ValueType::String => {
                    let s: ::std::string::String =
                        unsafe { FromNapiValue::from_napi_value(env.raw(), val.raw())? };
                    ::core::result::Result::Ok($crate::__serde_json::Value::String(s))
                }
                ValueType::Object => {
                    if val.is_array()? {
                        let arr: Array<'_> =
                            unsafe { FromNapiValue::from_napi_value(env.raw(), val.raw())? };
                        let len = arr.len();
                        let mut out = ::std::vec::Vec::with_capacity(len as usize);
                        for i in 0..len {
                            let elem: ::napi::bindgen_prelude::Unknown<'_> = arr
                                .get(i)?
                                .ok_or_else(|| ::napi::Error::from_reason("missing array element"))?;
                            out.push(napi_to_json_depth(env, elem, depth + 1)?);
                        }
                        ::core::result::Result::Ok($crate::__serde_json::Value::Array(out))
                    } else if val.is_typedarray()? || val.is_buffer()? {
                        let bytes: Uint8Array =
                            unsafe { FromNapiValue::from_napi_value(env.raw(), val.raw())? };
                        let out = bytes
                            .as_ref()
                            .iter()
                            .map(|&b| $crate::__serde_json::Value::Number(b.into()))
                            .collect();
                        ::core::result::Result::Ok($crate::__serde_json::Value::Array(out))
                    } else {
                        let obj: Object<'_> =
                            unsafe { FromNapiValue::from_napi_value(env.raw(), val.raw())? };
                        let keys = Object::keys(&obj)?;
                        let mut map = $crate::__serde_json::Map::new();
                        for k in keys {
                            let v: ::napi::bindgen_prelude::Unknown<'_> =
                                obj.get_named_property(&k)?;
                            if !matches!(v.get_type()?, ValueType::Undefined) {
                                map.insert(k, napi_to_json_depth(env, v, depth + 1)?);
                            }
                        }
                        ::core::result::Result::Ok($crate::__serde_json::Value::Object(map))
                    }
                }
                other => ::core::result::Result::Err(::napi::Error::from_reason(::std::format!(
                    "unsupported JS value type: {other:?}"
                ))),
            }
        }

        #[allow(dead_code)]
        pub(crate) struct PactumNapiJson(pub $crate::__serde_json::Value);

        impl ::napi::bindgen_prelude::TypeName for PactumNapiJson {
            fn type_name() -> &'static str {
                "unknown"
            }

            fn value_type() -> ::napi::ValueType {
                ::napi::ValueType::Unknown
            }
        }

        impl ::napi::bindgen_prelude::ValidateNapiValue for PactumNapiJson {
            unsafe fn validate(
                _env: ::napi::sys::napi_env,
                _napi_val: ::napi::sys::napi_value,
            ) -> ::napi::Result<::napi::sys::napi_value> {
                ::core::result::Result::Ok(::core::ptr::null_mut())
            }
        }

        impl ::napi::bindgen_prelude::ToNapiValue for PactumNapiJson {
            unsafe fn to_napi_value(
                env: ::napi::sys::napi_env,
                val: Self,
            ) -> ::napi::Result<::napi::sys::napi_value> {
                use ::napi::JsValue as _;
                let env_wrapper = ::napi::Env::from_raw(env);
                let unknown = json_to_napi(&env_wrapper, &val.0)?;
                ::core::result::Result::Ok(unknown.raw())
            }
        }

        impl ::napi::bindgen_prelude::FromNapiValue for PactumNapiJson {
            unsafe fn from_napi_value(
                env: ::napi::sys::napi_env,
                napi_val: ::napi::sys::napi_value,
            ) -> ::napi::Result<Self> {
                let env_wrapper = ::napi::Env::from_raw(env);
                let unknown = unsafe {
                    <::napi::bindgen_prelude::Unknown<'_> as ::napi::bindgen_prelude::FromNapiValue>::from_napi_value(env, napi_val)?
                };
                ::core::result::Result::Ok(Self(napi_to_json(&env_wrapper, unknown)?))
            }
        }

        #[allow(dead_code)]
        pub(crate) struct PactumNapiArgs(pub ::std::vec::Vec<$crate::__serde_json::Value>);

        impl ::napi::bindgen_prelude::JsValuesTupleIntoVec for PactumNapiArgs {
            fn into_vec(
                self,
                env: ::napi::sys::napi_env,
            ) -> ::napi::Result<::std::vec::Vec<::napi::sys::napi_value>> {
                let mut out = ::std::vec::Vec::with_capacity(self.0.len());
                for val in self.0 {
                    out.push(unsafe {
                        <PactumNapiJson as ::napi::bindgen_prelude::ToNapiValue>::to_napi_value(
                            env,
                            PactumNapiJson(val),
                        )?
                    });
                }
                ::core::result::Result::Ok(out)
            }
        }

        #[allow(dead_code)]
        pub(crate) type PactumJsMethod = ::napi::threadsafe_function::ThreadsafeFunction<
            PactumNapiArgs,
            ::napi::bindgen_prelude::Either<
                ::napi::bindgen_prelude::Promise<PactumNapiJson>,
                PactumNapiJson,
            >,
            PactumNapiArgs,
            ::napi::Status,
            false,
        >;

        #[allow(dead_code)]
        pub(crate) fn bind_js_method(
            env: &::napi::Env,
            obj: &::napi::bindgen_prelude::Object<'_>,
            camel: &str,
            snake: &str,
        ) -> ::napi::Result<PactumJsMethod> {
            use ::napi::bindgen_prelude::{
                Either, FromNapiValue, Function, JsObjectValue as _, Promise, Unknown, ValueType,
            };
            use ::napi::JsValue as _;
            let raw_fn: Unknown<'_> = {
                let candidate: Unknown<'_> = obj.get_named_property(camel)?;
                if matches!(candidate.get_type()?, ValueType::Undefined) {
                    obj.get_named_property(snake)?
                } else {
                    candidate
                }
            };
            if !matches!(raw_fn.get_type()?, ValueType::Function) {
                return ::core::result::Result::Err(::napi::Error::from_reason(::std::format!(
                    "JS resolver object missing method `{camel}` (or `{snake}`)"
                )));
            }
            let func: Function<'_, PactumNapiArgs, Either<Promise<PactumNapiJson>, PactumNapiJson>> =
                unsafe { FromNapiValue::from_napi_value(env.raw(), raw_fn.raw())? };
            let bound = func.bind(obj)?;
            bound
                .build_threadsafe_function::<PactumNapiArgs>()
                .callee_handled::<false>()
                .build()
        }

        #[allow(dead_code)]
        pub(crate) async fn call_js_async_method<R: $crate::__serde::de::DeserializeOwned>(
            method: &PactumJsMethod,
            args: ::std::vec::Vec<$crate::__serde_json::Value>,
        ) -> ::core::result::Result<R, $crate::Error> {
            use ::napi::bindgen_prelude::Either;
            let res = method
                .call_async_catch(PactumNapiArgs(args))
                .await
                .map_err(napi_err_to_pactum_err)?;
            let json_val = match res {
                Either::A(promise) => promise.await.map_err(napi_err_to_pactum_err)?.0,
                Either::B(val) => val.0,
            };
            $crate::__serde_json::from_value(json_val)
                .map_err(|err| $crate::Error::host("JS_RESOLVER_DECODE", err.to_string()))
        }

        #[allow(dead_code)]
        pub(crate) fn napi_err_to_pactum_err(err: ::napi::Error) -> $crate::Error {
            if let ::core::result::Result::Ok(parsed) =
                $crate::__serde_json::from_str::<$crate::Error>(&err.reason)
            {
                return parsed;
            }
            $crate::Error::host("JS_RESOLVER_ERROR", err.reason)
        }
    };
}
