//! Shared macro expansion engine for `pactum-annotations-macros` and `pactum-macros`.

use proc_macro2::TokenStream;
use syn::{DeriveInput, ItemFn, Result};

mod model;
mod rule;
pub mod scope;

/// Collect `///` documentation attached to an item, field, or variant.
pub fn extract_doc(attrs: &[syn::Attribute]) -> Option<String> {
    model::parse::extract_doc(attrs)
}

/// True for `#[deprecated]` / `#[deprecated(...)]` / `#[pactum(deprecated)]`.
pub fn is_deprecated(attrs: &[syn::Attribute]) -> bool {
    model::parse::is_deprecated(attrs)
}

/// Expand `#[derive(Model)]` / `#[derive(PactumModel)]` using `default_crate` as the runtime root.
pub fn expand_model(input: DeriveInput, default_crate: &str) -> Result<TokenStream> {
    model::expand(input, default_crate)
}

/// Expand `#[pactum_rule]` using `default_crate` as the runtime root.
pub fn expand_rule_attr(
    attr: TokenStream,
    input: ItemFn,
    default_crate: &str,
) -> Result<TokenStream> {
    rule::expand_pactum_rule(attr, input, default_crate)
}

/// Expand `define_rule!` using `default_crate` as the runtime root.
pub fn expand_define_rule(input: TokenStream, default_crate: &str) -> Result<TokenStream> {
    rule::expand_define_rule(input, default_crate)
}
