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

/// Scaffold BoltFFI once in a contract crate and register shared host FFI types.
///
/// The calling crate must depend on `boltffi`.
#[macro_export]
macro_rules! setup_boltffi {
    () => {
        ::boltffi::scaffolding!();

        /// Host-facing codec selector. Converts into [`pactum::Format`].
        #[::boltffi::data]
        #[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::marker::Copy)]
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

        /// One field or cross-field invariant failure exposed over BoltFFI.
        #[::boltffi::data]
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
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

        /// Discoverable invariant spec exposed over BoltFFI.
        #[::boltffi::data]
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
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

        /// Discoverable field schema exposed over BoltFFI.
        #[::boltffi::data]
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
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

        /// Discoverable command entry exposed over BoltFFI.
        #[::boltffi::data]
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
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

        /// Discoverable HTTP-style operation with optional passive route strings exposed over BoltFFI.
        #[::boltffi::data]
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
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
        #[::boltffi::data]
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::marker::Copy,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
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

        /// Parsed path segment AST exposed over BoltFFI for custom router adapters.
        #[::boltffi::data]
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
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

        /// Typed HTTP route descriptor exposed over BoltFFI for individual `@ METHOD "/path"` operations.
        #[::boltffi::data]
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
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

        /// Rich structured error exposed across BoltFFI (preserves machine code and field issues).
        #[::boltffi::error]
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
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

        impl ::core::convert::From<::boltffi::UnexpectedFfiCallbackError> for PactumBindError {
            fn from(err: ::boltffi::UnexpectedFfiCallbackError) -> Self {
                Self::Host {
                    code: "UNEXPECTED_HOST_ERROR".to_string(),
                    reason: err.message().to_string(),
                }
            }
        }
    };
}
