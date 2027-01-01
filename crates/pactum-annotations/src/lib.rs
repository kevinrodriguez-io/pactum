//! Declarative field normalization and validation for pactum contracts.
//!
//! This crate is IO-free and has zero codec or BoltFFI dependencies. Hosts and codecs call
//! [`Normalize`], [`Validate`], [`ScopedValidate`], and [`AsyncValidate`] around serialization;
//! they do not live here.
//!
//! # Key Exports
//!
//! - **Normalizers:** [`trim`], [`lowercase`], [`uppercase`], [`strip_whitespace`], [`clamp_i64`], [`clamp_f64`], [`ClampNum`].
//! - **Format & shape checks:** [`check_email`], [`check_phone_e164`], [`check_phone_locale`], [`check_uuid`], [`check_url`], [`check_slug`], [`check_charset`], [`check_hostname`], [`check_ip`], [`check_ipv4`], [`check_ipv6`], [`check_semver`], [`check_hex`], [`check_ymd`], [`check_rfc3339`].
//! - **Errors & context:** [`FieldIssue`], [`HostError`], [`AsyncValidationError`], [`ValidationContext`], [`CivilDate`].
//!
//! Full rule and error-code reference: <https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/annotations.md>
//! and <https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/errors.md>.
//!
//! ```rust
//! use pactum_annotations::{trim, check_email};
//!
//! let mut email = "  User@Example.com ".to_string();
//! trim(&mut email);
//! assert_eq!(email, "User@Example.com");
//! assert!(check_email("email", &email).is_ok());
//! ```

mod checks;
mod civil_date;
mod context;
mod email;
mod error;
mod formats;
mod norms;
mod phone;
mod schema;
mod traits;

#[doc(hidden)]
pub use async_trait as __async_trait;
#[doc(hidden)]
pub use serde as __serde;

pub use checks::{
    alphanumeric, ascii, bool_is_true, digits, ends_with, finite_f64, list_len, list_unique,
    list_unique_strings, non_empty, non_negative_i64, number_f64, number_i64, one_of, positive_i64,
    prefix_nested, starts_with, string_len, timestamp_ms, LengthUnit, NumericValue,
};
pub use civil_date::{check_rfc3339, check_ymd, CivilDate};
pub use context::ValidationContext;
pub use email::check_email;
pub use error::{AsyncValidationError, FieldIssue, HostError};
pub use formats::{
    check_charset, check_hex, check_hostname, check_ip, check_ipv4, check_ipv6, check_semver,
    check_slug, check_url, check_uuid,
};
pub use norms::{clamp_f64, clamp_i64, lowercase, strip_whitespace, trim, uppercase, ClampNum};
pub use phone::{check_phone_e164, check_phone_locale, dial_plan, DialPlan, DIAL_PLANS};
pub use schema::{CommandSpec, FieldSchema, InvariantSpec, ModelKind, ModelSchema, VariantSchema};
pub use traits::{
    AsyncCheckOutcome, AsyncCheckResult, AsyncValidate, CheckOutcome, Client, DescribeModel,
    IntoAsyncError, IntoSyncError, Normalize, ScopedValidate, Server, Validate,
};

/// Derive `Normalize`, `Validate`, and `DescribeModel` from `#[norm]` / `#[check]` / `#[constraint]`.
pub use pactum_annotations_macros::Model;

/// Alias for [`Model`] when disambiguation is preferred.
pub use pactum_annotations_macros::PactumModel;

/// Mark a pure function as a reusable field rule (`#[check(rule = …)]`).
pub use pactum_annotations_macros::pactum_rule;

/// Define composable, schema-aware normalizer + check pipelines.
pub use pactum_annotations_macros::define_rule;

/// Helper used by generated constraint code.
#[must_use]
pub fn constraint_issue(field: &str, code: &str, reason: &str) -> FieldIssue {
    FieldIssue::new(field, code, reason)
}
