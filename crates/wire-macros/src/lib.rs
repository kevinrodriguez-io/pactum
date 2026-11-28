//! Proc-macros for wire contract exports, composable rules, and catalogs.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{parse_macro_input, DeriveInput, Item, ItemFn};

mod contract;
mod export;

#[path = "../../wire-annotations-macros/src/model.rs"]
mod model;
#[path = "../../wire-annotations-macros/src/rule.rs"]
mod rule;

pub(crate) const DEFAULT_CRATE: &str = "::wire::__annotations";

/// Derive `Normalize`, `Validate`, and `DescribeModel` targeting `wire`.
#[proc_macro_derive(WireModel, attributes(norm, check, constraint, reply, wire))]
pub fn derive_wire_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match model::expand(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Mark a pure function as a reusable field rule (`#[check(rule = name)]`).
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

/// Export encode/decode helpers (structs/enums), command catalogs, or pure business-logic functions (`pub fn`).
#[proc_macro_attribute]
pub fn export(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr2: proc_macro2::TokenStream = attr.into();
    let item = parse_macro_input!(item as Item);
    match export::expand(attr2, item) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Expose `<snake>_schema() -> wire::ModelSchema` for any `DescribeModel` type.
#[proc_macro_attribute]
pub fn describe(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let item = parse_macro_input!(item as Item);
    let ident = match &item {
        Item::Struct(s) => Some(&s.ident),
        Item::Enum(e) => Some(&e.ident),
        _ => None,
    };
    if let Some(name) = ident {
        let snake = heck::ToSnakeCase::to_snake_case(name.to_string().as_str());
        let schema_fn = format_ident!("{snake}_schema");
        quote! {
            #item

            pub fn #schema_fn() -> ::wire::ModelSchema {
                <#name as ::wire::DescribeModel>::model_schema()
            }
        }
        .into()
    } else {
        quote! { #item }.into()
    }
}

/// Alias kept for derive-style docs; prefer `#[wire::export]`.
#[proc_macro_derive(WireExport)]
pub fn derive_wire_export(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match export::expand_derive(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Declare a contract registry (`contract_catalog`, `contract_idl_json`, `contract_json_schema`, `contract_openapi_json`, etc.).
#[proc_macro]
pub fn contract(input: TokenStream) -> TokenStream {
    let input2: proc_macro2::TokenStream = input.into();
    match contract::expand(input2) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}
