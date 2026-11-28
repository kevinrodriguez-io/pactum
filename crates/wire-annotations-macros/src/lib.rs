//! Proc-macros for `wire-annotations`.

use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput, ItemFn};

mod model;
mod rule;

pub(crate) const DEFAULT_CRATE: &str = "::wire_annotations";

/// Derive `Normalize`, `Validate`, and `DescribeModel` from `#[norm]` / `#[check]` / `#[constraint]`.
#[proc_macro_derive(WireModel, attributes(norm, check, constraint, reply, wire))]
pub fn derive_wire_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match model::expand(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Mark a pure function as a reusable field rule (`#[check(rule = name)]`).
///
/// Usage: `#[wire_rule(code = "INVALID_PAIRING_CODE")]`
#[proc_macro_attribute]
pub fn wire_rule(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr2: proc_macro2::TokenStream = attr.into();
    let input = parse_macro_input!(item as ItemFn);
    match rule::expand_wire_rule(attr2, input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Define composable, schema-aware normalizer + validation pipelines.
#[proc_macro]
pub fn define_rule(input: TokenStream) -> TokenStream {
    let input2: proc_macro2::TokenStream = input.into();
    match rule::expand_define_rule(input2) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}
