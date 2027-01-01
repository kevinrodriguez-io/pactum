//! Proc-macros for `pactum` contract exports, composable rules, and catalogs.
//!
//! Re-exported through the facade crate [`pactum`](https://docs.rs/pactum); prefer depending on
//! `pactum` directly instead of `pactum-macros`.
//!
//! # Provided Macros
//!
//! - `#[derive(Model)]` / `#[derive(PactumModel)]`: generates `Normalize`, `Validate`,
//!   `ScopedValidate`, `AsyncValidate`, and `DescribeModel` from `#[norm]`, `#[check]`, and
//!   `#[constraint]`.
//! - `define_rule!` / `#[pactum_rule]`: defines reusable composable normalization + validation rules.
//! - `#[export]`: generates codec/validation helpers (`encode_*`, `decode_*`, `validate_*`, and
//!   feature-gated BoltFFI `*_host` wrappers) on structs, enums, functions, and async resolver traits.
//! - `contract!`: emits typed `Endpoint` routes, `ops::*` markers, `route_of` / `format_path`,
//!   and IDL / JSON Schema / OpenAPI 3.1 / Agent Tools / TypeScript renderers.
//!
//! Documentation: <https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/annotations.md>.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::{parse_macro_input, DeriveInput, Error, Item, ItemFn};

mod contract;
mod export;

const DEFAULT_CRATE: &str = "::pactum::__annotations";

/// Derive `Normalize`, `Validate`, and `DescribeModel` targeting `pactum`.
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

/// Mark an async trait or `impl` block with `async_trait` (`Send` across native and `wasm32`).
#[proc_macro_attribute]
pub fn async_trait(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr2: proc_macro2::TokenStream = attr.into();
    let item2: proc_macro2::TokenStream = item.into();
    if attr2.is_empty() {
        quote! {
            #[::pactum::__async_trait::async_trait]
            #item2
        }
        .into()
    } else {
        quote! {
            #[::pactum::__async_trait::async_trait(#attr2)]
            #item2
        }
        .into()
    }
}

/// Export encode/decode helpers (structs/enums), command catalogs, traits, or business-logic functions (`pub fn` / `pub async fn`).
#[proc_macro_attribute]
pub fn export(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr2: proc_macro2::TokenStream = attr.into();
    let item = parse_macro_input!(item as Item);
    match export::expand(attr2, item) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Expose `<snake>_schema() -> pactum::ModelSchema` for any `DescribeModel` type.
#[proc_macro_attribute]
pub fn describe(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr2: proc_macro2::TokenStream = attr.into();
    if !attr2.is_empty() {
        return Error::new_spanned(attr2, "#[describe] does not accept arguments")
            .to_compile_error()
            .into();
    }
    let item = parse_macro_input!(item as Item);
    let (vis, name) = match &item {
        Item::Struct(s) => (&s.vis, &s.ident),
        Item::Enum(e) => (&e.vis, &e.ident),
        other => {
            return Error::new_spanned(other, "#[describe] only supports structs and enums")
                .to_compile_error()
                .into();
        }
    };
    let snake = heck::ToSnakeCase::to_snake_case(name.unraw().to_string().as_str());
    let schema_fn = format_ident!("{snake}_schema");
    quote! {
        #item

        #vis fn #schema_fn() -> ::pactum::ModelSchema {
            <#name as ::pactum::DescribeModel>::model_schema()
        }
    }
    .into()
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
