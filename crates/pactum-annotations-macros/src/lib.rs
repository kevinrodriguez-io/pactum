//! Proc-macros for `pactum-annotations`.

use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput, ItemFn};

const DEFAULT_CRATE: &str = "::pactum_annotations";

/// Derive `Normalize`, `Validate`, and `DescribeModel` from `#[norm]` / `#[check]` / `#[constraint]`.
#[proc_macro_derive(Model, attributes(norm, check, constraint, reply, pactum, wire))]
pub fn derive_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match pactum_syntax::expand_model(input, DEFAULT_CRATE) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Alias for [`Model`] when disambiguation is preferred.
#[proc_macro_derive(PactumModel, attributes(norm, check, constraint, reply, pactum, wire))]
pub fn derive_pactum_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match pactum_syntax::expand_model(input, DEFAULT_CRATE) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Mark a pure function as a reusable field rule (`#[check(rule = name)]`).
///
/// Usage: `#[pactum_rule(code = "INVALID_PAIRING_CODE")]`
#[proc_macro_attribute]
pub fn pactum_rule(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr2: proc_macro2::TokenStream = attr.into();
    let input = parse_macro_input!(item as ItemFn);
    match pactum_syntax::expand_rule_attr(attr2, input, DEFAULT_CRATE) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Define composable, schema-aware normalizer + validation pipelines.
#[proc_macro]
pub fn define_rule(input: TokenStream) -> TokenStream {
    let input2: proc_macro2::TokenStream = input.into();
    match pactum_syntax::expand_define_rule(input2, DEFAULT_CRATE) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}
