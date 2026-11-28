use std::collections::HashSet;

use heck::{ToLowerCamelCase, ToSnakeCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::{
    DeriveInput, Error, Expr, Fields, FnArg, GenericArgument, Ident, Item, ItemEnum, ItemFn,
    ItemStruct, Lit, Meta, Pat, Path, PathArguments, Result, ReturnType, Type,
};

const DEFAULT_MAX_FRAME_BYTES: usize = 512_000;

struct ExportOpts {
    max_frame_bytes: usize,
    reply_enum: Option<Ident>,
}

fn parse_opts(attr: TokenStream) -> Result<ExportOpts> {
    let mut opts = ExportOpts {
        max_frame_bytes: DEFAULT_MAX_FRAME_BYTES,
        reply_enum: None,
    };
    if attr.is_empty() {
        return Ok(opts);
    }
    let metas = syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated.parse2(attr)?;
    for meta in metas {
        match meta {
            Meta::NameValue(nv) if nv.path.is_ident("max_frame_bytes") => {
                let Expr::Lit(syn::ExprLit {
                    lit: Lit::Int(i), ..
                }) = nv.value
                else {
                    return Err(Error::new_spanned(
                        nv.value,
                        "max_frame_bytes expects an integer literal",
                    ));
                };
                opts.max_frame_bytes = i.base10_parse()?;
            }
            Meta::NameValue(nv) if nv.path.is_ident("reply_enum") => {
                let Expr::Path(p) = nv.value else {
                    return Err(Error::new_spanned(
                        nv.value,
                        "reply_enum expects an identifier",
                    ));
                };
                let ident = p
                    .path
                    .get_ident()
                    .cloned()
                    .ok_or_else(|| Error::new_spanned(p, "reply_enum expects an identifier"))?;
                opts.reply_enum = Some(ident);
            }
            other => return Err(Error::new_spanned(other, "unknown #[export] argument")),
        }
    }
    Ok(opts)
}

pub fn expand(attr: TokenStream, item: Item) -> Result<TokenStream> {
    match item {
        Item::Struct(item) => {
            let opts = parse_opts(attr)?;
            expand_struct(item, opts.max_frame_bytes)
        }
        Item::Enum(item) => {
            let opts = parse_opts(attr)?;
            expand_enum(item, opts)
        }
        Item::Fn(item) => expand_fn(attr, item),
        other => Err(Error::new_spanned(
            other,
            "#[pactum::export] only supports structs, enums, and pure functions",
        )),
    }
}

pub fn expand_derive(input: DeriveInput) -> Result<TokenStream> {
    let name = &input.ident;
    let snake = name.to_string().to_snake_case();
    let decode_fn = format_ident!("decode_{snake}");
    let encode_fn = format_ident!("encode_{snake}");
    let decode_with_fn = format_ident!("decode_{snake}_with");
    let encode_with_fn = format_ident!("encode_{snake}_with");
    let max = DEFAULT_MAX_FRAME_BYTES;
    Ok(quote! {
        pub fn #decode_fn(
            bytes: &[u8],
            format: ::pactum::Format,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode::<#name>(bytes, format, #max)
        }

        pub fn #encode_fn(
            value: #name,
            format: ::pactum::Format,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode(value, format, #max)
        }

        pub fn #decode_with_fn(
            bytes: &[u8],
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode_with::<#name>(bytes, format, #max, ctx)
        }

        pub fn #encode_with_fn(
            value: #name,
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode_with(value, format, #max, ctx)
        }
    })
}

fn expand_struct(item: ItemStruct, max_frame_bytes: usize) -> Result<TokenStream> {
    let name = &item.ident;
    let snake = name.to_string().to_snake_case();
    let decode_fn = format_ident!("decode_{snake}");
    let encode_fn = format_ident!("encode_{snake}");
    let decode_with_fn = format_ident!("decode_{snake}_with");
    let encode_with_fn = format_ident!("encode_{snake}_with");
    let host = host_fns(name, &decode_fn, &encode_fn);
    let napi = napi_fns(name, &decode_fn, &encode_fn);
    Ok(quote! {
        #[allow(unexpected_cfgs)]
        #[cfg_attr(feature = "uniffi", derive(::uniffi::Record))]
        #item

        pub fn #decode_fn(
            bytes: &[u8],
            format: ::pactum::Format,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode::<#name>(bytes, format, #max_frame_bytes)
        }

        pub fn #encode_fn(
            value: #name,
            format: ::pactum::Format,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode(value, format, #max_frame_bytes)
        }

        pub fn #decode_with_fn(
            bytes: &[u8],
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode_with::<#name>(bytes, format, #max_frame_bytes, ctx)
        }

        pub fn #encode_with_fn(
            value: #name,
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode_with(value, format, #max_frame_bytes, ctx)
        }

        #host
        #napi
    })
}

fn expand_enum(item: ItemEnum, opts: ExportOpts) -> Result<TokenStream> {
    let name = &item.ident;
    let snake = name.to_string().to_snake_case();
    let decode_fn = format_ident!("decode_{snake}");
    let encode_fn = format_ident!("encode_{snake}");
    let decode_with_fn = format_ident!("decode_{snake}_with");
    let encode_with_fn = format_ident!("encode_{snake}_with");
    let catalog_fn = format_ident!("{snake}_catalog");
    let catalog_host_fn = format_ident!("{snake}_catalog_host");
    let catalog_napi_fn = format_ident!("{snake}_catalog_napi");
    let max_frame_bytes = opts.max_frame_bytes;

    let mut commands = Vec::new();
    let mut reply_paths: Vec<(String, Path)> = Vec::new();
    let mut seen_replies = HashSet::new();

    for variant in &item.variants {
        let Some(reply_path) = parse_reply(&variant.attrs)? else {
            continue;
        };
        let reply = reply_short_name(&reply_path);
        if seen_replies.insert(reply.clone()) {
            reply_paths.push((reply.clone(), reply_path));
        }

        let wire_name = variant.ident.to_string().to_lower_camel_case();
        let fields = match &variant.fields {
            Fields::Named(named) => named
                .named
                .iter()
                .map(|f| {
                    let fname = f.ident.as_ref().unwrap().to_string();
                    let t = &f.ty;
                    let ty = quote!(#t).to_string().replace(' ', "");
                    quote! {
                        ::pactum::FieldSchema {
                            name: #fname.to_string(),
                            type_name: #ty.to_string(),
                            optional: false,
                            normalizers: ::std::vec::Vec::new(),
                            invariants: ::std::vec::Vec::new(),
                            items: ::core::option::Option::None,
                            map_keys: ::core::option::Option::None,
                            map_values: ::core::option::Option::None,
                        }
                    }
                })
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        commands.push(quote! {
            ::pactum::CommandSpec {
                name: #wire_name.to_string(),
                reply: #reply.to_string(),
                fields: vec![#(#fields),*],
                invariants: ::std::vec::Vec::new(),
            }
        });
    }

    let host = host_fns(name, &decode_fn, &encode_fn);
    let napi = napi_fns(name, &decode_fn, &encode_fn);

    let catalog = if commands.is_empty() {
        quote! {}
    } else {
        let mod_ident = format_ident!("__pactum_napi_cat_{snake}");
        let host_napi_catalog = quote! {
            #[allow(unexpected_cfgs)]
            mod #mod_ident {
                use super::*;
                #[cfg(feature = "napi")]
                #[::napi_derive::napi]
                pub fn #catalog_napi_fn(
                    env: &::napi::Env,
                ) -> ::napi::Result<::napi::bindgen_prelude::Unknown<'_>> {
                    let value = ::pactum::__serde_json::to_value(#catalog_fn())
                        .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                    crate::json_to_napi(env, &value)
                }
            }
            #[allow(unused_imports)]
            pub use #mod_ident::*;
        };
        quote! {
            pub fn #catalog_fn() -> ::std::vec::Vec<::pactum::CommandSpec> {
                #[allow(unused_imports)]
                use ::pactum::DescribeModel as _;
                let schema = <#name as ::pactum::DescribeModel>::model_schema();
                if !schema.commands.is_empty() {
                    schema.commands
                } else {
                    vec![#(#commands),*]
                }
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn #catalog_host_fn() -> ::std::vec::Vec<crate::PactumCommandSpec> {
                #catalog_fn()
                    .into_iter()
                    .map(crate::PactumCommandSpec::from)
                    .collect()
            }

            #host_napi_catalog
        }
    };

    let reply_enum_tokens = if let Some(reply_enum_ident) = opts.reply_enum {
        if reply_paths.is_empty() {
            return Err(Error::new_spanned(
                reply_enum_ident,
                "reply_enum requires at least one variant with #[reply(...)]",
            ));
        }
        let variants: Vec<_> = reply_paths
            .iter()
            .map(|(rname, rpath)| {
                let vident = format_ident!("{rname}");
                quote! {
                    #[serde(rename_all = "camelCase")]
                    #vident {
                        #[check(nested)]
                        value: #rpath
                    }
                }
            })
            .collect();
        let vis = &item.vis;
        quote! {
            #[::pactum::export(max_frame_bytes = #max_frame_bytes)]
            #[derive(Debug, Clone, PartialEq, ::pactum::__serde::Serialize, ::pactum::__serde::Deserialize, ::pactum::Model)]
            #[serde(tag = "reply", rename_all = "camelCase")]
            #vis enum #reply_enum_ident {
                #(#variants),*
            }
        }
    } else {
        quote! {}
    };

    Ok(quote! {
        #[allow(unexpected_cfgs)]
        #[cfg_attr(feature = "uniffi", derive(::uniffi::Enum))]
        #item

        pub fn #decode_fn(
            bytes: &[u8],
            format: ::pactum::Format,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode::<#name>(bytes, format, #max_frame_bytes)
        }

        pub fn #encode_fn(
            value: #name,
            format: ::pactum::Format,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode(value, format, #max_frame_bytes)
        }

        pub fn #decode_with_fn(
            bytes: &[u8],
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode_with::<#name>(bytes, format, #max_frame_bytes, ctx)
        }

        pub fn #encode_with_fn(
            value: #name,
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode_with(value, format, #max_frame_bytes, ctx)
        }

        #host
        #napi
        #catalog
        #reply_enum_tokens
    })
}

fn host_fns(name: &syn::Ident, decode_fn: &syn::Ident, encode_fn: &syn::Ident) -> TokenStream {
    let decode_host = format_ident!("{decode_fn}_host");
    let encode_host = format_ident!("{encode_fn}_host");
    quote! {
        #[allow(unexpected_cfgs)]
        #[cfg(feature = "uniffi")]
        #[::uniffi::export]
        pub fn #decode_host(
            bytes: ::std::vec::Vec<u8>,
            format: crate::HostFormat,
        ) -> ::core::result::Result<#name, crate::PactumBindError> {
            Ok(#decode_fn(&bytes, format.into())?)
        }

        #[allow(unexpected_cfgs)]
        #[cfg(feature = "uniffi")]
        #[::uniffi::export]
        pub fn #encode_host(
            value: #name,
            format: crate::HostFormat,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, crate::PactumBindError> {
            Ok(#encode_fn(value, format.into())?)
        }
    }
}

fn napi_fns(name: &syn::Ident, decode_fn: &syn::Ident, encode_fn: &syn::Ident) -> TokenStream {
    let decode_napi = format_ident!("{decode_fn}_napi");
    let encode_napi = format_ident!("{encode_fn}_napi");
    let mod_ident = format_ident!("__pactum_napi_{decode_fn}");
    quote! {
        #[allow(unexpected_cfgs)]
        mod #mod_ident {
            use super::*;

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn #decode_napi<'env>(
                env: &'env ::napi::Env,
                bytes: ::napi::bindgen_prelude::Uint8Array,
                wire_format: ::std::string::String,
            ) -> ::napi::Result<::napi::bindgen_prelude::Unknown<'env>> {
                let fmt = crate::parse_napi_format(&wire_format)?;
                let decoded = #decode_fn(bytes.as_ref(), fmt).map_err(crate::pactum_err_to_napi)?;
                let json = ::pactum::__serde_json::to_value(&decoded)
                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                crate::json_to_napi(env, &json)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn #encode_napi<'env>(
                env: &'env ::napi::Env,
                value: ::napi::bindgen_prelude::Unknown<'env>,
                wire_format: ::std::string::String,
            ) -> ::napi::Result<::napi::bindgen_prelude::Uint8Array> {
                let fmt = crate::parse_napi_format(&wire_format)?;
                let json = crate::napi_to_json(env, value)?;
                let typed: #name = ::pactum::__serde_json::from_value(json)
                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                let bytes = #encode_fn(typed, fmt).map_err(crate::pactum_err_to_napi)?;
                Ok(::napi::bindgen_prelude::Uint8Array::from(bytes))
            }
        }
        #[allow(unused_imports)]
        pub use #mod_ident::*;
    }
}

fn expand_fn(attr: TokenStream, item: ItemFn) -> Result<TokenStream> {
    if !attr.is_empty() {
        return Err(Error::new_spanned(
            attr,
            "#[export] on functions takes no arguments",
        ));
    }
    if item.sig.asyncness.is_some() {
        return Err(Error::new_spanned(
            &item.sig,
            "#[export] functions must be synchronous and deterministic (no async IO)",
        ));
    }
    if !item.sig.generics.params.is_empty() {
        return Err(Error::new_spanned(
            &item.sig.generics,
            "#[export] functions cannot have generic parameters",
        ));
    }

    let fn_ident = &item.sig.ident;
    let fn_name_str = fn_ident.to_string();
    let snake = fn_name_str.to_snake_case();
    let uniffi_fn = format_ident!("__pactum_uniffi_{snake}");
    let napi_fn = format_ident!("{snake}_napi");
    let napi_mod = format_ident!("__pactum_napi_fn_{snake}");

    let mut uniffi_params = Vec::new();
    let mut napi_params = Vec::new();
    let mut napi_decodes = Vec::new();
    let mut call_args = Vec::new();

    for input in &item.sig.inputs {
        match input {
            FnArg::Receiver(r) => {
                return Err(Error::new_spanned(
                    r,
                    "#[export] functions cannot take a self receiver",
                ));
            }
            FnArg::Typed(pat_ty) => {
                let Pat::Ident(pat_ident) = &*pat_ty.pat else {
                    return Err(Error::new_spanned(
                        &pat_ty.pat,
                        "#[export] function parameters must be simple identifiers",
                    ));
                };
                let arg_ident = &pat_ident.ident;
                let (wrapper_ty, call_arg) = match &*pat_ty.ty {
                    Type::Reference(ref_ty) => {
                        if ref_ty.mutability.is_some() {
                            return Err(Error::new_spanned(
                                ref_ty,
                                "#[export] functions must take owned values or shared references (&str, &[T], &T), not &mut",
                            ));
                        }
                        match &*ref_ty.elem {
                            Type::Path(p) if p.path.is_ident("str") => {
                                (quote!(::std::string::String), quote!(&#arg_ident))
                            }
                            Type::Slice(slice_ty) => {
                                let elem = &slice_ty.elem;
                                (quote!(::std::vec::Vec<#elem>), quote!(&#arg_ident))
                            }
                            other => (quote!(#other), quote!(&#arg_ident)),
                        }
                    }
                    other => (quote!(#other), quote!(#arg_ident)),
                };
                uniffi_params.push(quote! { #arg_ident: #wrapper_ty });
                napi_params.push(quote! { #arg_ident: ::napi::bindgen_prelude::Unknown<'env> });
                napi_decodes.push(quote! {
                    let #arg_ident: #wrapper_ty = {
                        let __json = crate::napi_to_json(env, #arg_ident)?;
                        ::pactum::__serde_json::from_value(__json)
                            .map_err(|err| ::napi::Error::from_reason(err.to_string()))?
                    };
                });
                call_args.push(call_arg);
            }
        }
    }

    let call_expr = quote! { #fn_ident(#(#call_args),*) };

    let (uniffi_ret, uniffi_body, napi_returns_unit, napi_body) = match &item.sig.output {
        ReturnType::Default => (
            quote! { () },
            quote! { #call_expr; },
            true,
            quote! {
                #(#napi_decodes)*
                #call_expr;
                ::core::result::Result::Ok(())
            },
        ),
        ReturnType::Type(_, ret_ty) => {
            if let Some(ok_ty) = split_pactum_result(ret_ty) {
                let (u_ok, u_map) = if is_unit_type(&ok_ty) {
                    (quote! { () }, quote! { __res.map_err(crate::PactumBindError::from) })
                } else if is_field_issue(&ok_ty) {
                    (
                        quote! { crate::PactumIssue },
                        quote! {
                            __res
                                .map(crate::PactumIssue::from)
                                .map_err(crate::PactumBindError::from)
                        },
                    )
                } else if is_vec_field_issue(&ok_ty) {
                    (
                        quote! { ::std::vec::Vec<crate::PactumIssue> },
                        quote! {
                            __res
                                .map(|items| items.into_iter().map(crate::PactumIssue::from).collect())
                                .map_err(crate::PactumBindError::from)
                        },
                    )
                } else {
                    (quote! { #ok_ty }, quote! { __res.map_err(crate::PactumBindError::from) })
                };

                let (n_unit, n_body) = if is_unit_type(&ok_ty) {
                    (
                        true,
                        quote! {
                            #(#napi_decodes)*
                            #call_expr.map_err(crate::pactum_err_to_napi)?;
                            ::core::result::Result::Ok(())
                        },
                    )
                } else {
                    (
                        false,
                        quote! {
                            #(#napi_decodes)*
                            let __val = #call_expr.map_err(crate::pactum_err_to_napi)?;
                            let __json = ::pactum::__serde_json::to_value(&__val)
                                .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                            crate::json_to_napi(env, &__json)
                        },
                    )
                };

                (
                    quote! { ::core::result::Result<#u_ok, crate::PactumBindError> },
                    quote! {
                        let __res = #call_expr;
                        #u_map
                    },
                    n_unit,
                    n_body,
                )
            } else if is_unit_type(ret_ty) {
                (
                    quote! { () },
                    quote! { #call_expr; },
                    true,
                    quote! {
                        #(#napi_decodes)*
                        #call_expr;
                        ::core::result::Result::Ok(())
                    },
                )
            } else if is_field_issue(ret_ty) {
                (
                    quote! { crate::PactumIssue },
                    quote! { crate::PactumIssue::from(#call_expr) },
                    false,
                    quote! {
                        #(#napi_decodes)*
                        let __val = #call_expr;
                        let __json = ::pactum::__serde_json::to_value(&__val)
                            .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                        crate::json_to_napi(env, &__json)
                    },
                )
            } else if is_vec_field_issue(ret_ty) {
                (
                    quote! { ::std::vec::Vec<crate::PactumIssue> },
                    quote! {
                        #call_expr
                            .into_iter()
                            .map(crate::PactumIssue::from)
                            .collect()
                    },
                    false,
                    quote! {
                        #(#napi_decodes)*
                        let __val = #call_expr;
                        let __json = ::pactum::__serde_json::to_value(&__val)
                            .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                        crate::json_to_napi(env, &__json)
                    },
                )
            } else {
                (
                    quote! { #ret_ty },
                    quote! { #call_expr },
                    false,
                    quote! {
                        #(#napi_decodes)*
                        let __val = #call_expr;
                        let __json = ::pactum::__serde_json::to_value(&__val)
                            .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                        crate::json_to_napi(env, &__json)
                    },
                )
            }
        }
    };

    let needs_env = !napi_params.is_empty() || !napi_returns_unit;
    let napi_fn_item = match (needs_env, napi_returns_unit) {
        (false, true) => quote! {
            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn #napi_fn() -> ::napi::Result<()> {
                #napi_body
            }
        },
        (true, true) => quote! {
            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn #napi_fn<'env>(
                env: &'env ::napi::Env,
                #(#napi_params),*
            ) -> ::napi::Result<()> {
                #napi_body
            }
        },
        (true, false) => quote! {
            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn #napi_fn<'env>(
                env: &'env ::napi::Env,
                #(#napi_params),*
            ) -> ::napi::Result<::napi::bindgen_prelude::Unknown<'env>> {
                #napi_body
            }
        },
        (false, false) => unreachable!("non-unit return always needs env"),
    };

    Ok(quote! {
        #item

        #[allow(unexpected_cfgs)]
        #[cfg(feature = "uniffi")]
        #[::uniffi::export(name = #fn_name_str)]
        pub fn #uniffi_fn(#(#uniffi_params),*) -> #uniffi_ret {
            #uniffi_body
        }

        #[allow(unexpected_cfgs)]
        mod #napi_mod {
            use super::*;
            #napi_fn_item
        }
        #[allow(unused_imports)]
        pub use #napi_mod::*;
    })
}

fn is_unit_type(ty: &Type) -> bool {
    matches!(ty, Type::Tuple(t) if t.elems.is_empty())
}

fn is_field_issue(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "FieldIssue")
    )
}

fn is_vec_field_issue(ty: &Type) -> bool {
    let Type::Path(p) = ty else { return false };
    let Some(last) = p.path.segments.last() else {
        return false;
    };
    if last.ident != "Vec" {
        return false;
    }
    let PathArguments::AngleBracketed(args) = &last.arguments else {
        return false;
    };
    if args.args.len() != 1 {
        return false;
    }
    matches!(
        args.args.first(),
        Some(GenericArgument::Type(inner)) if is_field_issue(inner)
    )
}

fn split_pactum_result(ty: &Type) -> Option<Type> {
    let Type::Path(p) = ty else { return None };
    let last = p.path.segments.last()?;
    if last.ident != "Result" {
        return None;
    }
    let PathArguments::AngleBracketed(args) = &last.arguments else {
        return None;
    };
    if args.args.len() != 2 {
        return None;
    }
    let mut iter = args.args.iter();
    let Some(GenericArgument::Type(ok_ty)) = iter.next() else {
        return None;
    };
    let Some(GenericArgument::Type(Type::Path(err_path))) = iter.next() else {
        return None;
    };
    if err_path
        .path
        .segments
        .last()
        .is_some_and(|s| s.ident == "Error" || s.ident == "PactumError" || s.ident == "WireError")
    {
        Some(ok_ty.clone())
    } else {
        None
    }
}

fn parse_reply(attrs: &[syn::Attribute]) -> Result<Option<Path>> {
    for attr in attrs {
        let is_reply = attr
            .path()
            .segments
            .last()
            .is_some_and(|s| s.ident == "reply");
        if !is_reply {
            continue;
        }
        match &attr.meta {
            Meta::List(list) => {
                let path: Path = syn::parse2(list.tokens.clone())?;
                return Ok(Some(path));
            }
            Meta::Path(path) => {
                return Ok(Some(path.clone()));
            }
            _ => {}
        }
    }
    Ok(None)
}

fn reply_short_name(path: &Path) -> String {
    path.segments
        .last()
        .map(|s| s.ident.to_string())
        .unwrap_or_else(|| quote!(#path).to_string().replace(' ', ""))
}
