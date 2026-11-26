//! Transport-free contract primitives: annotate, validate, encode, decode.
//!
//! Rust owns annotated models, command invariants, and encode/decode. The host
//! owns routing, processing, the database, and tooling.

pub use wire_annotations::{
    alphanumeric, ascii, bool_is_true, check_email, check_phone_e164, check_phone_locale,
    check_rfc3339, check_ymd, clamp_f64, clamp_i64, constraint_violation, dial_plan, digits,
    ends_with, finite_f64, list_len, list_unique_strings, lowercase, non_empty, non_negative_i64,
    number_f64, number_i64, one_of, positive_i64, prefix_nested, starts_with, strip_whitespace,
    string_len, timestamp_ms, trim, uppercase, wire_rule, CivilDate, CommandSpec, DescribeModel,
    DialPlan, FieldSchema, FieldViolation, InvariantSpec, LengthUnit, ModelKind, ModelSchema,
    Normalize, Validate, ValidationContext, WireModel, DIAL_PLANS,
};

pub use wire_core::{
    decode, encode, peek_string_field, render_idl_json, ContractCatalog, OperationSpec, WireError,
    WireFormat,
};

pub use wire_macros::{describe, export};

/// Scaffold UniFFI once in a contract crate and pull in the wasm2 allocator on `wasm32`.
///
/// The calling crate must depend on `uniffi` (and `uniffi-runtime-wasm` for wasm32 targets).
#[macro_export]
macro_rules! setup_uniffi {
    () => {
        ::uniffi::setup_scaffolding!();

        #[cfg(target_arch = "wasm32")]
        extern crate uniffi_runtime_wasm as _;

        /// Host-facing codec selector. Converts into [`wire::WireFormat`].
        #[derive(Debug, Clone, Copy, ::uniffi::Enum)]
        pub enum HostFormat {
            Binary,
            Json,
        }

        impl From<HostFormat> for $crate::WireFormat {
            fn from(value: HostFormat) -> Self {
                match value {
                    HostFormat::Binary => $crate::WireFormat::Binary,
                    HostFormat::Json => $crate::WireFormat::Json,
                }
            }
        }

        /// Flat error UniFFI can throw. Carries the Rust `WireError` display text.
        #[derive(Debug, Clone, ::uniffi::Error, ::thiserror::Error)]
        #[uniffi(flat_error)]
        pub enum WireBindError {
            #[error("{reason}")]
            Failed { reason: String },
        }

        impl From<$crate::WireError> for WireBindError {
            fn from(value: $crate::WireError) -> Self {
                Self::Failed {
                    reason: value.to_string(),
                }
            }
        }
    };
}
