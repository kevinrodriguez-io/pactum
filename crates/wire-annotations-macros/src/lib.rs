//! Proc-macros for `wire-annotations`.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{parse_macro_input, Attribute, DeriveInput, ItemFn, Meta, MetaNameValue};

mod model;

/// Derive `Normalize`, `Validate`, and `DescribeModel`.
#[proc_macro_derive(WireModel, attributes(norm, check, constraint, reply))]
pub fn derive_wire_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match model::expand(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Attribute on a pure function that can be referenced as `#[check(rule = name)]`.
///
/// Usage: `#[wire_rule(code = "INVALID_PAIRING_CODE")]`
#[proc_macro_attribute]
pub fn wire_rule(attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut code = "CUSTOM_RULE".to_string();
    if !attr.is_empty() {
        if let Ok(nv) = syn::parse::<MetaNameValue>(attr.clone()) {
            if nv.path.is_ident("code") {
                if let syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(s),
                    ..
                }) = nv.value
                {
                    code = s.value();
                }
            }
        } else if let Ok(meta) = syn::parse::<Meta>(attr) {
            if let Meta::NameValue(nv) = meta {
                if nv.path.is_ident("code") {
                    if let syn::Expr::Lit(syn::ExprLit {
                        lit: syn::Lit::Str(s),
                        ..
                    }) = nv.value
                    {
                        code = s.value();
                    }
                }
            }
        }
    }

    let input = parse_macro_input!(item as ItemFn);
    let name = &input.sig.ident;
    let spec_name = format_ident!("{name}_rule_spec");
    let detail = format!("custom rule {name}");
    quote! {
        #input

        pub fn #spec_name() -> ::wire_annotations::InvariantSpec {
            ::wire_annotations::InvariantSpec {
                code: #code.to_string(),
                field: ::core::option::Option::None,
                kind: "rule".to_string(),
                detail: #detail.to_string(),
            }
        }
    }
    .into()
}

pub(crate) fn attr_path_is(attr: &Attribute, name: &str) -> bool {
    attr.path()
        .segments
        .last()
        .is_some_and(|seg| seg.ident == name)
}
