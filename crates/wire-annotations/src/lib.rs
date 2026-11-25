//! Declarative field normalization and validation for wire contracts.
//!
//! This crate is IO-free. Hosts and codecs call `Normalize` and `Validate` around
//! serialization; they do not live here.

mod checks;
mod civil_date;
mod context;
mod email;
mod error;
mod norms;
mod phone;
mod schema;
mod traits;

pub use checks::{
    alphanumeric, ascii, bool_is_true, digits, ends_with, finite_f64, list_len, list_unique_strings,
    non_empty, non_negative_i64, number_f64, number_i64, one_of, positive_i64, prefix_nested,
    starts_with, string_len, timestamp_ms, LengthUnit,
};
pub use civil_date::{check_rfc3339, check_ymd, CivilDate};
pub use context::ValidationContext;
pub use email::check_email;
pub use error::FieldViolation;
pub use norms::{clamp_f64, clamp_i64, lowercase, strip_whitespace, trim, uppercase};
pub use phone::{check_phone_e164, check_phone_locale, dial_plan, DialPlan, DIAL_PLANS};
pub use schema::{CommandSpec, FieldSchema, InvariantSpec, ModelKind, ModelSchema};
pub use traits::{DescribeModel, Normalize, Validate};

/// Derive `Normalize`, `Validate`, and `DescribeModel` from `#[norm]` / `#[check]` / `#[constraint]`.
pub use wire_annotations_macros::WireModel;

/// Mark a pure function as a reusable field rule (`#[check(rule = …)]`).
pub use wire_annotations_macros::wire_rule;

/// Helper used by generated constraint code.
pub fn constraint_violation(
    field: &str,
    code: &str,
    reason: &str,
) -> FieldViolation {
    FieldViolation::new(field, code, reason)
}
