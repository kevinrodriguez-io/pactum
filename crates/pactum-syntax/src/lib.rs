//! Shared `syn`/`quote` macro expansion engine for `pactum-annotations-macros` and `pactum-macros`.
//!
//! Internal implementation crate providing:
//! - `#[derive(Model)]` parsing, serde wire-name fidelity, schema emission, and validation expansion.
//! - `define_rule!` and `#[pactum_rule]` expansion.
//! - `scope(...)` parsing shared by `#[derive(Model)]` and `#[pactum::export]`.
//!
//! Most users should depend on [`pactum`](https://docs.rs/pactum) rather than this crate directly.
//! See <https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/index.md>.

use proc_macro2::TokenStream;
use syn::{DeriveInput, ItemFn, Result};

mod model;
mod rule;
pub mod scope;

/// Collect `///` documentation attached to an item, field, or variant.
#[must_use]
pub fn extract_doc(attrs: &[syn::Attribute]) -> Option<String> {
    model::parse::extract_doc(attrs)
}

/// True for `#[deprecated]` / `#[deprecated(...)]` / `#[pactum(deprecated)]`.
#[must_use]
pub fn is_deprecated(attrs: &[syn::Attribute]) -> bool {
    model::parse::is_deprecated(attrs)
}

/// Subset of `#[serde(...)]` attributes relevant to wire names and field optionality.
#[derive(Debug, Clone, Default)]
pub struct SerdeMeta {
    pub rename: Option<String>,
    rename_all: model::RenameRule,
    rename_all_fields: Option<model::RenameRule>,
    pub skip: bool,
    pub skip_serializing_if: bool,
    pub default: bool,
    pub flatten: bool,
}

impl SerdeMeta {
    /// Apply container-level `rename_all` (if any) to a Rust field identifier.
    #[must_use]
    pub fn apply_field_rename_all(&self, ident: &str) -> String {
        self.rename_all.apply_field(ident)
    }

    /// Apply variant-level `rename_all` or enum-level `rename_all_fields` to a variant field identifier.
    #[must_use]
    pub fn apply_variant_field_rename_all(&self, enum_meta: &Self, ident: &str) -> String {
        if !matches!(self.rename_all, model::RenameRule::None) {
            self.rename_all.apply_field(ident)
        } else if let Some(rule) = enum_meta.rename_all_fields {
            rule.apply_field(ident)
        } else {
            ident.strip_prefix("r#").unwrap_or(ident).to_string()
        }
    }

    /// Apply container-level `rename_all` (if any) to a Rust enum variant identifier.
    #[must_use]
    pub fn apply_variant_rename_all(&self, ident: &str) -> String {
        self.rename_all.apply_variant(ident)
    }

    /// Apply container-level `rename_all` (if any) to a Rust field identifier.
    #[must_use]
    pub fn apply_rename_all(&self, ident: &str) -> String {
        self.apply_field_rename_all(ident)
    }

    /// True if an explicit `#[serde(rename_all = "...")]` was parsed.
    #[must_use]
    pub fn has_rename_all(&self) -> bool {
        !matches!(self.rename_all, model::RenameRule::None)
    }
}

/// Parse wire-relevant `#[serde(...)]` attributes from an item, variant, or field.
#[must_use]
pub fn parse_serde_meta(attrs: &[syn::Attribute]) -> SerdeMeta {
    let parsed = model::parse::parse_serde_attrs(attrs);
    SerdeMeta {
        rename: parsed.rename,
        rename_all: parsed.rename_all,
        rename_all_fields: parsed.rename_all_fields,
        skip: parsed.skip,
        skip_serializing_if: parsed.skip_serializing_if,
        default: parsed.default,
        flatten: parsed.flatten,
    }
}

/// True if `ty` has `Option` as its final path segment.
#[must_use]
pub fn is_option_type(ty: &syn::Type) -> bool {
    model::parse::is_option(ty)
}

/// Expand `#[derive(Model)]` / `#[derive(PactumModel)]` using `default_crate` as the runtime root.
pub fn expand_model(input: DeriveInput, default_crate: &str) -> Result<TokenStream> {
    model::expand(&input, default_crate)
}

/// Expand `#[pactum_rule]` using `default_crate` as the runtime root.
pub fn expand_rule_attr(
    attr: TokenStream,
    input: ItemFn,
    default_crate: &str,
) -> Result<TokenStream> {
    rule::expand_pactum_rule(&attr, &input, default_crate)
}

/// Expand `define_rule!` using `default_crate` as the runtime root.
pub fn expand_define_rule(input: TokenStream, default_crate: &str) -> Result<TokenStream> {
    rule::expand_define_rule(input, default_crate)
}
