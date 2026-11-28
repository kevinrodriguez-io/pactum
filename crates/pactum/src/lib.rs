//! Transport-free Rust contract primitives & shared pure business logic: annotate, compute, validate, encode, decode.
//!
//! Rust owns annotated models, command invariants, **any pure business logic** shared across
//! surfaces (calculations, state machines, permissions, derived view state, parsers, and validation),
//! and encode/decode. The host owns routing, processing, the database, and tooling.

#[doc(hidden)]
pub use pactum_annotations as __annotations;
#[doc(hidden)]
pub use serde as __serde;
#[doc(hidden)]
pub use serde_json as __serde_json;

pub use pactum_annotations::{
    alphanumeric, ascii, bool_is_true, check_charset, check_email, check_phone_e164,
    check_phone_locale, check_rfc3339, check_slug, check_url, check_uuid, check_ymd, clamp_f64,
    clamp_i64, constraint_issue, dial_plan, digits, ends_with, finite_f64, list_len,
    list_unique, list_unique_strings, lowercase, non_empty, non_negative_i64, number_f64,
    number_i64, one_of, positive_i64, prefix_nested, starts_with, string_len, strip_whitespace,
    timestamp_ms, trim, uppercase, CheckOutcome, CivilDate, ClampNum, CommandSpec, DescribeModel,
    DialPlan, FieldIssue, FieldSchema, InvariantSpec, LengthUnit, ModelKind, ModelSchema,
    Normalize, NumericValue, Validate, ValidationContext, VariantSchema, DIAL_PLANS,
};

#[cfg(feature = "json")]
pub use pactum_core::{
    render_agent_tools_json, render_idl_json, render_json_schema, render_openapi_json,
    RouteBinding,
};
pub use pactum_core::{
    decode, decode_with, encode, encode_with, format_segments, parse_path_template,
    peek_string_field, render_owned_segments, render_segments, validate_model, validate_model_with,
    ClientEnvelope, ContractCatalog, Error, Format, OperationSpec, PactumError, PathSegment,
    PathSegmentMeta, PathStyle, RouteMeta, ServerEnvelope, WireFormat,
};

pub use pactum_macros::{
    contract, define_rule, describe, export, pactum_rule, Model, PactumExport, PactumModel,
};

/// Scaffold UniFFI once in a contract crate and pull in the wasm2 allocator on `wasm32`.
///
/// The calling crate must depend on `uniffi` (and `uniffi-runtime-wasm` for wasm32 targets).
#[macro_export]
macro_rules! setup_uniffi {
    () => {
        ::uniffi::setup_scaffolding!();

        #[cfg(target_arch = "wasm32")]
        extern crate uniffi_runtime_wasm as _;

        /// Host-facing codec selector. Converts into [`pactum::Format`].
        #[derive(Debug, Clone, Copy, ::uniffi::Enum)]
        pub enum HostFormat {
            Binary,
            Json,
        }

        impl From<HostFormat> for $crate::Format {
            fn from(value: HostFormat) -> Self {
                match value {
                    HostFormat::Binary => $crate::Format::Binary,
                    HostFormat::Json => $crate::Format::Json,
                }
            }
        }

        /// One field or cross-field invariant failure exposed over UniFFI.
        #[derive(Debug, Clone, PartialEq, Eq, ::uniffi::Record)]
        pub struct PactumIssue {
            pub field: String,
            pub code: String,
            pub reason: String,
        }

        impl From<$crate::FieldIssue> for PactumIssue {
            fn from(v: $crate::FieldIssue) -> Self {
                Self {
                    field: v.field,
                    code: v.code,
                    reason: v.reason,
                }
            }
        }

        /// Discoverable invariant spec exposed over UniFFI.
        #[derive(Debug, Clone, PartialEq, Eq, ::uniffi::Record)]
        pub struct PactumInvariantSpec {
            pub code: String,
            pub field: ::core::option::Option<String>,
            pub kind: String,
            pub detail: String,
        }

        impl From<$crate::InvariantSpec> for PactumInvariantSpec {
            fn from(v: $crate::InvariantSpec) -> Self {
                Self {
                    code: v.code,
                    field: v.field,
                    kind: v.kind,
                    detail: v.detail,
                }
            }
        }

        /// Discoverable field schema exposed over UniFFI.
        #[derive(Debug, Clone, PartialEq, Eq, ::uniffi::Record)]
        pub struct PactumFieldSchema {
            pub name: String,
            pub type_name: String,
            pub optional: bool,
            pub normalizers: ::std::vec::Vec<String>,
            pub invariants: ::std::vec::Vec<PactumInvariantSpec>,
        }

        impl From<$crate::FieldSchema> for PactumFieldSchema {
            fn from(v: $crate::FieldSchema) -> Self {
                Self {
                    name: v.name,
                    type_name: v.type_name,
                    optional: v.optional,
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
        #[derive(Debug, Clone, PartialEq, Eq, ::uniffi::Record)]
        pub struct PactumCommandSpec {
            pub name: String,
            pub reply: String,
            pub fields: ::std::vec::Vec<PactumFieldSchema>,
            pub invariants: ::std::vec::Vec<PactumInvariantSpec>,
        }

        impl From<$crate::CommandSpec> for PactumCommandSpec {
            fn from(v: $crate::CommandSpec) -> Self {
                Self {
                    name: v.name,
                    reply: v.reply,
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
        #[derive(Debug, Clone, PartialEq, Eq, ::uniffi::Record)]
        pub struct PactumOperationSpec {
            pub name: String,
            pub body: ::core::option::Option<String>,
            pub response: String,
            pub method: ::core::option::Option<String>,
            pub path: ::core::option::Option<String>,
            pub status: ::core::option::Option<u16>,
        }

        impl From<$crate::OperationSpec> for PactumOperationSpec {
            fn from(v: $crate::OperationSpec) -> Self {
                Self {
                    name: v.name,
                    body: v.body,
                    response: v.response,
                    method: v.method,
                    path: v.path,
                    status: v.status,
                }
            }
        }

        /// Syntax preset for rendering parameterized paths and trailing wildcards across routers.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, ::uniffi::Enum)]
        pub enum PactumPathStyle {
            Brace,
            BraceStar,
            BraceDots,
            BracePath,
            ColonStar,
            ColonWildcard,
            Angle,
        }

        impl From<PactumPathStyle> for $crate::PathStyle {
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
        #[derive(Debug, Clone, PartialEq, Eq, ::uniffi::Enum)]
        pub enum PactumPathSegment {
            Static { value: String },
            Param { name: String },
            Wildcard { name: String },
        }

        impl From<$crate::PathSegmentMeta> for PactumPathSegment {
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
        #[derive(Debug, Clone, PartialEq, Eq, ::uniffi::Record)]
        pub struct PactumRoute {
            pub name: String,
            pub method: String,
            pub path: String,
            pub pattern: String,
            pub status: u16,
            pub colon_path: String,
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
                        let pat = format!("{} {}", meta.method, rendered);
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

        impl From<$crate::RouteMeta> for PactumRoute {
            fn from(v: $crate::RouteMeta) -> Self {
                Self::from_meta_styled(v, ::core::option::Option::None)
            }
        }

        /// Rich structured error exposed across UniFFI (preserves machine code and field issues).
        #[derive(Debug, Clone, PartialEq, Eq, ::uniffi::Error, ::thiserror::Error)]
        pub enum PactumBindError {
            #[error("{reason}")]
            FrameTooLarge {
                reason: String,
                max_frame_bytes: u64,
                actual_bytes: u64,
            },
            #[error("{reason}")]
            Codec { reason: String },
            #[error("{code}: {reason}")]
            Invalid {
                code: String,
                reason: String,
                issues: ::std::vec::Vec<PactumIssue>,
            },
        }

        impl From<$crate::Error> for PactumBindError {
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
                }
            }
        }
    };
}

/// Scaffold NAPI-RS direct JS object conversion helpers in a Node bindings crate.
#[macro_export]
macro_rules! setup_napi {
    () => {
        pub(crate) fn parse_napi_format(name: &str) -> ::napi::Result<$crate::Format> {
            match name {
                "json" => ::core::result::Result::Ok($crate::Format::Json),
                "binary" => ::core::result::Result::Ok($crate::Format::Binary),
                other => ::core::result::Result::Err(::napi::Error::from_reason(format!(
                    "unknown format {other}"
                ))),
            }
        }

        pub(crate) fn pactum_err_to_napi(err: $crate::Error) -> ::napi::Error {
            let payload = $crate::__serde_json::to_string(&err)
                .unwrap_or_else(|_| format!("[{}] {}", err.code(), err.reason()));
            ::napi::Error::from_reason(payload)
        }

        pub(crate) fn json_to_napi<'env>(
            env: &'env ::napi::Env,
            val: &$crate::__serde_json::Value,
        ) -> ::napi::Result<::napi::bindgen_prelude::Unknown<'env>> {
            use ::napi::bindgen_prelude::{Null, Object, ToNapiValue};
            match val {
                $crate::__serde_json::Value::Null => ToNapiValue::into_unknown(Null, env),
                $crate::__serde_json::Value::Bool(b) => ToNapiValue::into_unknown(*b, env),
                $crate::__serde_json::Value::Number(n) => {
                    if let Some(i) = n.as_i64() {
                        ToNapiValue::into_unknown(i, env)
                    } else {
                        ToNapiValue::into_unknown(n.as_f64().unwrap_or(0.0), env)
                    }
                }
                $crate::__serde_json::Value::String(s) => ToNapiValue::into_unknown(s.as_str(), env),
                $crate::__serde_json::Value::Array(arr) => {
                    let mut out = env.create_array(arr.len() as u32)?;
                    for (idx, item) in arr.iter().enumerate() {
                        out.set(idx as u32, json_to_napi(env, item)?)?;
                    }
                    ToNapiValue::into_unknown(out, env)
                }
                $crate::__serde_json::Value::Object(map) => {
                    let mut out = Object::new(env)?;
                    for (k, v) in map {
                        out.set_named_property(k, json_to_napi(env, v)?)?;
                    }
                    ToNapiValue::into_unknown(out, env)
                }
            }
        }

        pub(crate) fn napi_to_json(
            env: &::napi::Env,
            val: ::napi::bindgen_prelude::Unknown<'_>,
        ) -> ::napi::Result<$crate::__serde_json::Value> {
            use ::napi::bindgen_prelude::{Array, FromNapiValue, Object, ValueType};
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
                    if f.fract() == 0.0 && f >= (i64::MIN as f64) && f <= (i64::MAX as f64) {
                        ::core::result::Result::Ok($crate::__serde_json::Value::Number(
                            (f as i64).into(),
                        ))
                    } else {
                        let num = $crate::__serde_json::Number::from_f64(f)
                            .unwrap_or_else(|| $crate::__serde_json::Number::from(0));
                        ::core::result::Result::Ok($crate::__serde_json::Value::Number(num))
                    }
                }
                ValueType::String => {
                    let s: String =
                        unsafe { FromNapiValue::from_napi_value(env.raw(), val.raw())? };
                    ::core::result::Result::Ok($crate::__serde_json::Value::String(s))
                }
                ValueType::Object => {
                    if val.is_array()? {
                        let arr: Array =
                            unsafe { FromNapiValue::from_napi_value(env.raw(), val.raw())? };
                        let len = arr.len();
                        let mut out = ::std::vec::Vec::with_capacity(len as usize);
                        for i in 0..len {
                            let elem: ::napi::bindgen_prelude::Unknown<'_> = arr
                                .get(i)?
                                .ok_or_else(|| ::napi::Error::from_reason("missing array element"))?;
                            out.push(napi_to_json(env, elem)?);
                        }
                        ::core::result::Result::Ok($crate::__serde_json::Value::Array(out))
                    } else {
                        let obj: Object =
                            unsafe { FromNapiValue::from_napi_value(env.raw(), val.raw())? };
                        let keys = Object::keys(&obj)?;
                        let mut map = $crate::__serde_json::Map::new();
                        for k in keys {
                            let v: ::napi::bindgen_prelude::Unknown<'_> =
                                obj.get_named_property(&k)?;
                            if !matches!(v.get_type()?, ValueType::Undefined) {
                                map.insert(k, napi_to_json(env, v)?);
                            }
                        }
                        ::core::result::Result::Ok($crate::__serde_json::Value::Object(map))
                    }
                }
                other => ::core::result::Result::Err(::napi::Error::from_reason(format!(
                    "unsupported JS value type: {other:?}"
                ))),
            }
        }
    };
}
