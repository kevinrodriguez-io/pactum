use std::collections::HashSet;

use heck::{ToLowerCamelCase, ToSnakeCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::{DeriveInput, Error, Expr, Fields, Ident, Item, ItemEnum, ItemStruct, Lit, Meta, Path, Result};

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
    let opts = parse_opts(attr)?;
    match item {
        Item::Struct(item) => expand_struct(item, opts.max_frame_bytes),
        Item::Enum(item) => expand_enum(item, opts),
        other => Err(Error::new_spanned(
            other,
            "#[wire::export] only supports structs and enums",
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
            format: ::wire::WireFormat,
        ) -> ::core::result::Result<#name, ::wire::WireError> {
            ::wire::decode::<#name>(bytes, format, #max)
        }

        pub fn #encode_fn(
            value: #name,
            format: ::wire::WireFormat,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::wire::WireError> {
            ::wire::encode(value, format, #max)
        }

        pub fn #decode_with_fn(
            bytes: &[u8],
            format: ::wire::WireFormat,
            ctx: &::wire::ValidationContext,
        ) -> ::core::result::Result<#name, ::wire::WireError> {
            ::wire::decode_with::<#name>(bytes, format, #max, ctx)
        }

        pub fn #encode_with_fn(
            value: #name,
            format: ::wire::WireFormat,
            ctx: &::wire::ValidationContext,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::wire::WireError> {
            ::wire::encode_with(value, format, #max, ctx)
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
            format: ::wire::WireFormat,
        ) -> ::core::result::Result<#name, ::wire::WireError> {
            ::wire::decode::<#name>(bytes, format, #max_frame_bytes)
        }

        pub fn #encode_fn(
            value: #name,
            format: ::wire::WireFormat,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::wire::WireError> {
            ::wire::encode(value, format, #max_frame_bytes)
        }

        pub fn #decode_with_fn(
            bytes: &[u8],
            format: ::wire::WireFormat,
            ctx: &::wire::ValidationContext,
        ) -> ::core::result::Result<#name, ::wire::WireError> {
            ::wire::decode_with::<#name>(bytes, format, #max_frame_bytes, ctx)
        }

        pub fn #encode_with_fn(
            value: #name,
            format: ::wire::WireFormat,
            ctx: &::wire::ValidationContext,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::wire::WireError> {
            ::wire::encode_with(value, format, #max_frame_bytes, ctx)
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
                        ::wire::FieldSchema {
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
            ::wire::CommandSpec {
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
        let mod_ident = format_ident!("__wire_napi_cat_{snake}");
        let host_napi_catalog = quote! {
            #[allow(unexpected_cfgs)]
            mod #mod_ident {
                use super::*;
                #[cfg(feature = "napi")]
                #[::napi_derive::napi]
                pub fn #catalog_napi_fn(
                    env: &::napi::Env,
                ) -> ::napi::Result<::napi::bindgen_prelude::Unknown<'_>> {
                    let value = ::wire::__serde_json::to_value(#catalog_fn())
                        .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                    json_to_napi(env, &value)
                }
            }
            #[allow(unused_imports)]
            pub use #mod_ident::*;
        };
        quote! {
            pub fn #catalog_fn() -> ::std::vec::Vec<::wire::CommandSpec> {
                #[allow(unused_imports)]
                use ::wire::DescribeModel as _;
                let schema = <#name as ::wire::DescribeModel>::model_schema();
                if !schema.commands.is_empty() {
                    schema.commands
                } else {
                    vec![#(#commands),*]
                }
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn #catalog_host_fn() -> ::std::vec::Vec<WireCommandSpec> {
                #catalog_fn().into_iter().map(WireCommandSpec::from).collect()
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
            #[::wire::export(max_frame_bytes = #max_frame_bytes)]
            #[derive(Debug, Clone, PartialEq, ::wire::__serde::Serialize, ::wire::__serde::Deserialize, ::wire::WireModel)]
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
            format: ::wire::WireFormat,
        ) -> ::core::result::Result<#name, ::wire::WireError> {
            ::wire::decode::<#name>(bytes, format, #max_frame_bytes)
        }

        pub fn #encode_fn(
            value: #name,
            format: ::wire::WireFormat,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::wire::WireError> {
            ::wire::encode(value, format, #max_frame_bytes)
        }

        pub fn #decode_with_fn(
            bytes: &[u8],
            format: ::wire::WireFormat,
            ctx: &::wire::ValidationContext,
        ) -> ::core::result::Result<#name, ::wire::WireError> {
            ::wire::decode_with::<#name>(bytes, format, #max_frame_bytes, ctx)
        }

        pub fn #encode_with_fn(
            value: #name,
            format: ::wire::WireFormat,
            ctx: &::wire::ValidationContext,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::wire::WireError> {
            ::wire::encode_with(value, format, #max_frame_bytes, ctx)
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
            format: HostFormat,
        ) -> ::core::result::Result<#name, WireBindError> {
            Ok(#decode_fn(&bytes, format.into())?)
        }

        #[allow(unexpected_cfgs)]
        #[cfg(feature = "uniffi")]
        #[::uniffi::export]
        pub fn #encode_host(
            value: #name,
            format: HostFormat,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, WireBindError> {
            Ok(#encode_fn(value, format.into())?)
        }
    }
}

fn napi_fns(name: &syn::Ident, decode_fn: &syn::Ident, encode_fn: &syn::Ident) -> TokenStream {
    let decode_napi = format_ident!("{decode_fn}_napi");
    let encode_napi = format_ident!("{encode_fn}_napi");
    let mod_ident = format_ident!("__wire_napi_{decode_fn}");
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
                let fmt = parse_napi_format(&wire_format)?;
                let decoded = #decode_fn(bytes.as_ref(), fmt).map_err(wire_err_to_napi)?;
                let json = ::wire::__serde_json::to_value(&decoded)
                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                json_to_napi(env, &json)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn #encode_napi<'env>(
                env: &'env ::napi::Env,
                value: ::napi::bindgen_prelude::Unknown<'env>,
                wire_format: ::std::string::String,
            ) -> ::napi::Result<::napi::bindgen_prelude::Uint8Array> {
                let fmt = parse_napi_format(&wire_format)?;
                let json = napi_to_json(env, value)?;
                let typed: #name = ::wire::__serde_json::from_value(json)
                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                let bytes = #encode_fn(typed, fmt).map_err(wire_err_to_napi)?;
                Ok(::napi::bindgen_prelude::Uint8Array::from(bytes))
            }
        }
        #[allow(unused_imports)]
        pub use #mod_ident::*;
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
