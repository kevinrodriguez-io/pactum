use std::collections::HashSet;

use heck::{ToLowerCamelCase, ToSnakeCase, ToUpperCamelCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::{
    DeriveInput, Error, Fields, FnArg, GenericArgument, Ident, Item, ItemEnum, ItemFn, ItemStruct,
    ItemTrait, Meta, Pat, Path, PathArguments, Result, ReturnType, TraitItem, Type,
    TypeParamBound,
};

const DEFAULT_MAX_FRAME_BYTES: usize = 512_000;

#[derive(Clone)]
struct ExportScopeOpt {
    name: Ident,
    resolver: Option<Path>,
    feature: Option<String>,
    scope_type: Option<Path>,
}

struct ExportOpts {
    max_frame_bytes: usize,
    reply_enum: Option<Ident>,
    resolver: Option<Path>,
    feature: Option<String>,
    scopes: Vec<ExportScopeOpt>,
}

fn parse_opts(attr: TokenStream) -> Result<ExportOpts> {
    let mut opts = ExportOpts {
        max_frame_bytes: DEFAULT_MAX_FRAME_BYTES,
        reply_enum: None,
        resolver: None,
        feature: None,
        scopes: Vec::new(),
    };
    if attr.is_empty() {
        return Ok(opts);
    }
    let parser = |input: syn::parse::ParseStream<'_>| {
        while !input.is_empty() {
            let key: Ident = input.parse()?;
            if key == "scope" {
                let content;
                syn::parenthesized!(content in input);
                let name: Ident = content.parse()?;
                let mut sc = ExportScopeOpt {
                    name,
                    resolver: None,
                    feature: None,
                    scope_type: None,
                };
                while content.peek(syn::Token![,]) {
                    let _ = content.parse::<syn::Token![,]>()?;
                    if content.is_empty() {
                        break;
                    }
                    let sk: Ident = content.parse()?;
                    content.parse::<syn::Token![=]>()?;
                    match sk.to_string().as_str() {
                        "resolver" => {
                            sc.resolver = Some(content.parse::<Path>()?);
                        }
                        "feature" => {
                            let s: syn::LitStr = content.parse()?;
                            sc.feature = Some(s.value());
                        }
                        "scope_type" | "type" => {
                            sc.scope_type = Some(content.parse::<Path>()?);
                        }
                        other => {
                            return Err(Error::new(
                                sk.span(),
                                format!("unknown scope(...) argument `{other}`"),
                            ));
                        }
                    }
                }
                opts.scopes.push(sc);
            } else {
                input.parse::<syn::Token![=]>()?;
                match key.to_string().as_str() {
                    "max_frame_bytes" => {
                        let lit: syn::LitInt = input.parse()?;
                        opts.max_frame_bytes = lit.base10_parse()?;
                    }
                    "reply_enum" => {
                        let ident: Ident = input.parse()?;
                        opts.reply_enum = Some(ident);
                    }
                    "resolver" => {
                        opts.resolver = Some(input.parse::<Path>()?);
                    }
                    "feature" => {
                        let s: syn::LitStr = input.parse()?;
                        opts.feature = Some(s.value());
                    }
                    other => {
                        return Err(Error::new(
                            key.span(),
                            format!("unknown #[export] argument `{other}`"),
                        ));
                    }
                }
            }
            if input.peek(syn::Token![,]) {
                let _ = input.parse::<syn::Token![,]>()?;
            } else {
                break;
            }
        }
        Ok(())
    };
    parser.parse2(attr)?;
    Ok(opts)
}

pub fn expand(attr: TokenStream, item: Item) -> Result<TokenStream> {
    match item {
        Item::Struct(item) => {
            let opts = parse_opts(attr)?;
            expand_struct(item, opts)
        }
        Item::Enum(item) => {
            let opts = parse_opts(attr)?;
            expand_enum(item, opts)
        }
        Item::Fn(item) => {
            let opts = parse_opts(attr)?;
            expand_fn(opts, item)
        }
        Item::Trait(item) => {
            let opts = parse_opts(attr)?;
            expand_trait(opts, item)
        }
        other => Err(Error::new_spanned(
            other,
            "#[pactum::export] only supports structs, enums, traits, and functions",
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

fn has_model_derive(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if !attr.path().is_ident("derive") {
            return false;
        }
        let Ok(metas) = attr.parse_args_with(
            syn::punctuated::Punctuated::<Path, syn::Token![,]>::parse_terminated,
        ) else {
            return false;
        };
        metas.iter().any(|p| {
            p.segments
                .last()
                .is_some_and(|s| s.ident == "Model" || s.ident == "PactumModel")
        })
    })
}

fn push_forwarded_pactum_attrs(attrs: &mut Vec<syn::Attribute>, opts: &ExportOpts) {
    if !has_model_derive(attrs) {
        return;
    }
    if let Some(res) = &opts.resolver {
        attrs.push(syn::parse_quote!(#[pactum(resolver = #res)]));
    }
    for sc in &opts.scopes {
        let name = &sc.name;
        let mut parts: Vec<TokenStream> = vec![quote!(#name)];
        if let Some(res) = &sc.resolver {
            parts.push(quote!(resolver = #res));
        }
        if let Some(feat) = &sc.feature {
            parts.push(quote!(feature = #feat));
        }
        if let Some(st) = &sc.scope_type {
            parts.push(quote!(scope_type = #st));
        }
        attrs.push(syn::parse_quote!(#[pactum(scope(#(#parts),*))]));
    }
}

fn cfg_for_feature(feature: Option<&str>) -> TokenStream {
    match feature {
        Some(f) => quote! { #[cfg(feature = #f)] },
        None => TokenStream::new(),
    }
}

fn companion_path(path: &Path, suffix: &str) -> Path {
    let mut out = path.clone();
    if let Some(last) = out.segments.last_mut() {
        last.ident = format_ident!("{}_{}", last.ident, suffix);
    }
    out
}

fn scope_marker_type(model_name: &Ident, sc: &ExportScopeOpt) -> TokenStream {
    match sc.name.to_string().as_str() {
        "server" => quote! { ::pactum::Server },
        "client" => quote! { ::pactum::Client },
        _ => {
            if let Some(st) = &sc.scope_type {
                quote! { #st }
            } else {
                let zst = format_ident!(
                    "{model_name}{}Scope",
                    sc.name.to_string().to_upper_camel_case()
                );
                quote! { #zst }
            }
        }
    }
}

fn scoped_and_async_model_fns(name: &Ident, opts: &ExportOpts) -> TokenStream {
    let snake = name.to_string().to_snake_case();
    let max_frame_bytes = opts.max_frame_bytes;
    let mut out = TokenStream::new();

    if let Some(res_path) = &opts.resolver {
        out.extend(emit_async_model_fns(
            name,
            &snake,
            None,
            quote! { () },
            res_path,
            max_frame_bytes,
            None,
        ));
    }

    for sc in &opts.scopes {
        let s_snake = sc.name.to_string().to_snake_case();
        let scope_ty = scope_marker_type(name, sc);
        let cfg = cfg_for_feature(sc.feature.as_deref());

        let validate_fn = format_ident!("validate_{snake}_{s_snake}");
        let validate_with_fn = format_ident!("validate_{snake}_{s_snake}_with");
        let decode_fn = format_ident!("decode_{snake}_{s_snake}");
        let decode_with_fn = format_ident!("decode_{snake}_{s_snake}_with");
        let encode_fn = format_ident!("encode_{snake}_{s_snake}");
        let encode_with_fn = format_ident!("encode_{snake}_{s_snake}_with");

        let validate_host = format_ident!("{validate_fn}_host");
        let decode_host = format_ident!("{decode_fn}_host");
        let encode_host = format_ident!("{encode_fn}_host");

        let validate_napi = format_ident!("{validate_fn}_napi");
        let decode_napi = format_ident!("{decode_fn}_napi");
        let encode_napi = format_ident!("{encode_fn}_napi");
        let napi_mod = format_ident!("__pactum_napi_{snake}_{s_snake}");

        out.extend(quote! {
            #cfg
            pub fn #validate_fn(value: #name) -> ::core::result::Result<#name, ::pactum::Error> {
                ::pactum::validate_model_scoped::<#scope_ty, #name>(value)
            }

            #cfg
            pub fn #validate_with_fn(
                value: #name,
                ctx: &::pactum::ValidationContext,
            ) -> ::core::result::Result<#name, ::pactum::Error> {
                ::pactum::validate_model_scoped_with::<#scope_ty, #name>(value, ctx)
            }

            #cfg
            pub fn #decode_fn(
                bytes: &[u8],
                format: ::pactum::Format,
            ) -> ::core::result::Result<#name, ::pactum::Error> {
                ::pactum::decode_scoped::<#scope_ty, #name>(bytes, format, #max_frame_bytes)
            }

            #cfg
            pub fn #decode_with_fn(
                bytes: &[u8],
                format: ::pactum::Format,
                ctx: &::pactum::ValidationContext,
            ) -> ::core::result::Result<#name, ::pactum::Error> {
                ::pactum::decode_scoped_with::<#scope_ty, #name>(bytes, format, #max_frame_bytes, ctx)
            }

            #cfg
            pub fn #encode_fn(
                value: #name,
                format: ::pactum::Format,
            ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
                ::pactum::encode_scoped::<#scope_ty, #name>(value, format, #max_frame_bytes)
            }

            #cfg
            pub fn #encode_with_fn(
                value: #name,
                format: ::pactum::Format,
                ctx: &::pactum::ValidationContext,
            ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
                ::pactum::encode_scoped_with::<#scope_ty, #name>(value, format, #max_frame_bytes, ctx)
            }

            #cfg
            #[allow(unexpected_cfgs)]
            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn #validate_host(value: #name) -> ::core::result::Result<#name, crate::PactumBindError> {
                Ok(#validate_fn(value)?)
            }

            #cfg
            #[allow(unexpected_cfgs)]
            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn #decode_host(
                bytes: ::std::vec::Vec<u8>,
                format: crate::HostFormat,
            ) -> ::core::result::Result<#name, crate::PactumBindError> {
                Ok(#decode_fn(&bytes, format.into())?)
            }

            #cfg
            #[allow(unexpected_cfgs)]
            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn #encode_host(
                value: #name,
                format: crate::HostFormat,
            ) -> ::core::result::Result<::std::vec::Vec<u8>, crate::PactumBindError> {
                Ok(#encode_fn(value, format.into())?)
            }

            #cfg
            #[allow(unexpected_cfgs)]
            mod #napi_mod {
                use super::*;

                #[cfg(feature = "napi")]
                #[::napi_derive::napi]
                pub fn #validate_napi<'env>(
                    env: &'env ::napi::Env,
                    value: ::napi::bindgen_prelude::Unknown<'env>,
                ) -> ::napi::Result<::napi::bindgen_prelude::Unknown<'env>> {
                    let json = crate::napi_to_json(env, value)?;
                    let typed: #name = ::pactum::__serde_json::from_value(json)
                        .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                    let validated = #validate_fn(typed).map_err(crate::pactum_err_to_napi)?;
                    let out = ::pactum::__serde_json::to_value(&validated)
                        .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                    crate::json_to_napi(env, &out)
                }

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
            #cfg
            #[allow(unused_imports)]
            pub use #napi_mod::*;
        });

        if let Some(res_path) = &sc.resolver {
            out.extend(emit_async_model_fns(
                name,
                &snake,
                Some(&s_snake),
                scope_ty,
                res_path,
                max_frame_bytes,
                sc.feature.as_deref(),
            ));
        }
    }

    out
}

fn emit_async_model_fns(
    name: &Ident,
    snake: &str,
    scope_snake: Option<&str>,
    scope_ty: TokenStream,
    res_path: &Path,
    max_frame_bytes: usize,
    feature: Option<&str>,
) -> TokenStream {
    let cfg = cfg_for_feature(feature);
    let prefix = match scope_snake {
        Some(s) => format!("{snake}_{s}"),
        None => snake.to_string(),
    };
    let validate_fn = format_ident!("validate_{prefix}_async");
    let validate_with_fn = format_ident!("validate_{prefix}_async_with");
    let decode_fn = format_ident!("decode_{prefix}_async");
    let decode_with_fn = format_ident!("decode_{prefix}_async_with");

    let validate_host = format_ident!("{validate_fn}_host");
    let decode_host = format_ident!("{decode_fn}_host");

    let validate_napi = format_ident!("{validate_fn}_napi");
    let decode_napi = format_ident!("{decode_fn}_napi");
    let napi_mod = format_ident!("__pactum_napi_{prefix}_async");

    let res_uniffi = companion_path(res_path, "pactum_uniffi");
    let from_uniffi = companion_path(res_path, "pactum_from_uniffi");
    let from_napi = companion_path(res_path, "pactum_from_napi");

    quote! {
        #cfg
        pub async fn #validate_fn<R: #res_path + ?::core::marker::Sized + ::core::marker::Sync>(
            value: #name,
            resolver: &R,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::validate_model_async_in::<#scope_ty, #name, R>(value, resolver).await
        }

        #cfg
        pub async fn #validate_with_fn<R: #res_path + ?::core::marker::Sized + ::core::marker::Sync>(
            value: #name,
            ctx: &::pactum::ValidationContext,
            resolver: &R,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::validate_model_async_in_with::<#scope_ty, #name, R>(value, ctx, resolver).await
        }

        #cfg
        pub async fn #decode_fn<R: #res_path + ?::core::marker::Sized + ::core::marker::Sync>(
            bytes: &[u8],
            format: ::pactum::Format,
            resolver: &R,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode_async_in::<#scope_ty, #name, R>(bytes, format, #max_frame_bytes, resolver).await
        }

        #cfg
        pub async fn #decode_with_fn<R: #res_path + ?::core::marker::Sized + ::core::marker::Sync>(
            bytes: &[u8],
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
            resolver: &R,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode_async_in_with::<#scope_ty, #name, R>(bytes, format, #max_frame_bytes, ctx, resolver).await
        }

        #cfg
        #[allow(unexpected_cfgs)]
        #[cfg(feature = "uniffi")]
        #[::uniffi::export]
        pub async fn #validate_host(
            value: #name,
            resolver: ::std::sync::Arc<#res_uniffi>,
        ) -> ::core::result::Result<#name, crate::PactumBindError> {
            let __res = #from_uniffi(resolver);
            Ok(#validate_fn(value, __res.as_ref()).await?)
        }

        #cfg
        #[allow(unexpected_cfgs)]
        #[cfg(feature = "uniffi")]
        #[::uniffi::export]
        pub async fn #decode_host(
            bytes: ::std::vec::Vec<u8>,
            format: crate::HostFormat,
            resolver: ::std::sync::Arc<#res_uniffi>,
        ) -> ::core::result::Result<#name, crate::PactumBindError> {
            let __res = #from_uniffi(resolver);
            Ok(#decode_fn(&bytes, format.into(), __res.as_ref()).await?)
        }

        #cfg
        #[allow(unexpected_cfgs)]
        mod #napi_mod {
            use super::*;

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn #validate_napi<'env>(
                env: &'env ::napi::Env,
                value: ::napi::bindgen_prelude::Unknown<'env>,
                resolver: ::napi::bindgen_prelude::Unknown<'env>,
            ) -> ::napi::Result<::napi::bindgen_prelude::PromiseRaw<'env, ::napi::bindgen_prelude::Unknown<'env>>> {
                let __json = crate::napi_to_json(env, value)?;
                let __typed: #name = ::pactum::__serde_json::from_value(__json)
                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                let __res = #from_napi(env, resolver)?;
                env.spawn_future_with_callback(
                    async move {
                        let __validated = #validate_fn(__typed, __res.as_ref())
                            .await
                            .map_err(crate::pactum_err_to_napi)?;
                        ::pactum::__serde_json::to_value(&__validated)
                            .map_err(|err| ::napi::Error::from_reason(err.to_string()))
                    },
                    |env, __out| crate::json_to_napi(env, &__out),
                )
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn #decode_napi<'env>(
                env: &'env ::napi::Env,
                bytes: ::napi::bindgen_prelude::Uint8Array,
                wire_format: ::std::string::String,
                resolver: ::napi::bindgen_prelude::Unknown<'env>,
            ) -> ::napi::Result<::napi::bindgen_prelude::PromiseRaw<'env, ::napi::bindgen_prelude::Unknown<'env>>> {
                let __fmt = crate::parse_napi_format(&wire_format)?;
                let __owned_bytes = bytes.as_ref().to_vec();
                let __res = #from_napi(env, resolver)?;
                env.spawn_future_with_callback(
                    async move {
                        let __decoded = #decode_fn(&__owned_bytes, __fmt, __res.as_ref())
                            .await
                            .map_err(crate::pactum_err_to_napi)?;
                        ::pactum::__serde_json::to_value(&__decoded)
                            .map_err(|err| ::napi::Error::from_reason(err.to_string()))
                    },
                    |env, __out| crate::json_to_napi(env, &__out),
                )
            }
        }
        #cfg
        #[allow(unused_imports)]
        pub use #napi_mod::*;
    }
}

fn expand_struct(mut item: ItemStruct, opts: ExportOpts) -> Result<TokenStream> {
    let max_frame_bytes = opts.max_frame_bytes;
    let cfg = cfg_for_feature(opts.feature.as_deref());
    push_forwarded_pactum_attrs(&mut item.attrs, &opts);

    let name = &item.ident;
    let snake = name.to_string().to_snake_case();
    let decode_fn = format_ident!("decode_{snake}");
    let encode_fn = format_ident!("encode_{snake}");
    let decode_with_fn = format_ident!("decode_{snake}_with");
    let encode_with_fn = format_ident!("encode_{snake}_with");
    let host = host_fns(name, &decode_fn, &encode_fn);
    let napi = napi_fns(name, &decode_fn, &encode_fn);
    let extra = scoped_and_async_model_fns(name, &opts);
    Ok(quote! {
        #cfg
        #[allow(unexpected_cfgs)]
        #[cfg_attr(feature = "uniffi", derive(::uniffi::Record))]
        #item

        #cfg
        pub fn #decode_fn(
            bytes: &[u8],
            format: ::pactum::Format,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode::<#name>(bytes, format, #max_frame_bytes)
        }

        #cfg
        pub fn #encode_fn(
            value: #name,
            format: ::pactum::Format,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode(value, format, #max_frame_bytes)
        }

        #cfg
        pub fn #decode_with_fn(
            bytes: &[u8],
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode_with::<#name>(bytes, format, #max_frame_bytes, ctx)
        }

        #cfg
        pub fn #encode_with_fn(
            value: #name,
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode_with(value, format, #max_frame_bytes, ctx)
        }

        #cfg
        #host
        #cfg
        #napi
        #extra
    })
}

fn expand_enum(mut item: ItemEnum, opts: ExportOpts) -> Result<TokenStream> {
    push_forwarded_pactum_attrs(&mut item.attrs, &opts);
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
    let extra = scoped_and_async_model_fns(name, &opts);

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
                            ts_type: ::core::option::Option::None,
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

            #[allow(unexpected_cfgs)]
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

    let cfg = cfg_for_feature(opts.feature.as_deref());
    Ok(quote! {
        #cfg
        #[allow(unexpected_cfgs)]
        #[cfg_attr(feature = "uniffi", derive(::uniffi::Enum))]
        #item

        #cfg
        pub fn #decode_fn(
            bytes: &[u8],
            format: ::pactum::Format,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode::<#name>(bytes, format, #max_frame_bytes)
        }

        #cfg
        pub fn #encode_fn(
            value: #name,
            format: ::pactum::Format,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode(value, format, #max_frame_bytes)
        }

        #cfg
        pub fn #decode_with_fn(
            bytes: &[u8],
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode_with::<#name>(bytes, format, #max_frame_bytes, ctx)
        }

        #cfg
        pub fn #encode_with_fn(
            value: #name,
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode_with(value, format, #max_frame_bytes, ctx)
        }

        #cfg
        #host
        #cfg
        #napi
        #cfg
        #catalog
        #cfg
        #reply_enum_tokens
        #extra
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

fn extract_trait_object_param(ty: &Type) -> Option<(Path, bool)> {
    match ty {
        Type::Reference(ref_ty) if ref_ty.mutability.is_none() => {
            if let Type::TraitObject(to) = &*ref_ty.elem {
                for b in &to.bounds {
                    if let TypeParamBound::Trait(tb) = b {
                        return Some((tb.path.clone(), false));
                    }
                }
            }
            None
        }
        Type::Path(p) => {
            let last = p.path.segments.last()?;
            if last.ident != "Arc" {
                return None;
            }
            let PathArguments::AngleBracketed(args) = &last.arguments else {
                return None;
            };
            if args.args.len() != 1 {
                return None;
            }
            if let Some(GenericArgument::Type(Type::TraitObject(to))) = args.args.first() {
                for b in &to.bounds {
                    if let TypeParamBound::Trait(tb) = b {
                        return Some((tb.path.clone(), true));
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn lower_ref_param(ty: &Type, arg_ident: &Ident) -> Result<(TokenStream, TokenStream, bool)> {
    match ty {
        Type::Reference(ref_ty) => {
            if ref_ty.mutability.is_some() {
                return Err(Error::new_spanned(
                    ref_ty,
                    "#[export] functions must take owned values or shared references (&str, &[T], &T, &dyn Trait), not &mut",
                ));
            }
            match &*ref_ty.elem {
                Type::Path(p) if p.path.is_ident("str") => {
                    Ok((quote!(::std::string::String), quote!(&#arg_ident), true))
                }
                Type::Slice(slice_ty) => {
                    let elem = &slice_ty.elem;
                    Ok((quote!(::std::vec::Vec<#elem>), quote!(&#arg_ident), true))
                }
                other => Ok((quote!(#other), quote!(&#arg_ident), true)),
            }
        }
        other => Ok((quote!(#other), quote!(#arg_ident), false)),
    }
}

fn expand_fn(opts: ExportOpts, item: ItemFn) -> Result<TokenStream> {
    if opts.reply_enum.is_some() || opts.resolver.is_some() || !opts.scopes.is_empty() {
        return Err(Error::new_spanned(
            &item.sig,
            "#[export] on functions only supports `feature = \"...\"`",
        ));
    }
    if !item.sig.generics.params.is_empty() {
        return Err(Error::new_spanned(
            &item.sig.generics,
            "#[export] functions cannot have generic parameters",
        ));
    }

    let cfg = cfg_for_feature(opts.feature.as_deref());
    let is_async = item.sig.asyncness.is_some();
    let fn_ident = &item.sig.ident;
    let fn_name_str = fn_ident.to_string();
    let snake = fn_name_str.to_snake_case();
    let uniffi_fn = format_ident!("__pactum_uniffi_{snake}");
    let napi_fn = format_ident!("{snake}_napi");
    let napi_mod = format_ident!("__pactum_napi_fn_{snake}");

    let mut uniffi_params = Vec::new();
    let mut uniffi_pre_calls = Vec::new();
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

                if let Some((trait_path, is_arc)) = extract_trait_object_param(&pat_ty.ty) {
                    let uniffi_trait = companion_path(&trait_path, "pactum_uniffi");
                    let from_uniffi = companion_path(&trait_path, "pactum_from_uniffi");
                    let from_napi = companion_path(&trait_path, "pactum_from_napi");

                    uniffi_params.push(quote! { #arg_ident: ::std::sync::Arc<#uniffi_trait> });
                    uniffi_pre_calls.push(quote! {
                        let #arg_ident = #from_uniffi(#arg_ident);
                    });

                    napi_params.push(quote! { #arg_ident: ::napi::bindgen_prelude::Unknown<'env> });
                    napi_decodes.push(quote! {
                        let #arg_ident = #from_napi(env, #arg_ident)?;
                    });

                    if is_arc {
                        call_args.push(quote! { #arg_ident });
                    } else {
                        call_args.push(quote! { #arg_ident.as_ref() });
                    }
                    continue;
                }

                let (wrapper_ty, call_arg, _) = lower_ref_param(&pat_ty.ty, arg_ident)?;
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

    let call_expr = if is_async {
        quote! { #fn_ident(#(#call_args),*).await }
    } else {
        quote! { #fn_ident(#(#call_args),*) }
    };

    let (uniffi_ret, uniffi_body, napi_returns_unit, napi_sync_body, napi_async_body) = match &item.sig.output {
        ReturnType::Default => (
            quote! { () },
            quote! {
                #(#uniffi_pre_calls)*
                #call_expr;
            },
            true,
            quote! {
                #(#napi_decodes)*
                #call_expr;
                ::core::result::Result::Ok(())
            },
            quote! {
                #(#napi_decodes)*
                env.spawn_future(async move {
                    #call_expr;
                    ::core::result::Result::Ok(())
                })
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

                let (n_unit, n_sync, n_async) = if is_unit_type(&ok_ty) {
                    (
                        true,
                        quote! {
                            #(#napi_decodes)*
                            #call_expr.map_err(crate::pactum_err_to_napi)?;
                            ::core::result::Result::Ok(())
                        },
                        quote! {
                            #(#napi_decodes)*
                            env.spawn_future(async move {
                                #call_expr.map_err(crate::pactum_err_to_napi)?;
                                ::core::result::Result::Ok(())
                            })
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
                        quote! {
                            #(#napi_decodes)*
                            env.spawn_future_with_callback(
                                async move {
                                    let __val = #call_expr.map_err(crate::pactum_err_to_napi)?;
                                    ::pactum::__serde_json::to_value(&__val)
                                        .map_err(|err| ::napi::Error::from_reason(err.to_string()))
                                },
                                |env, __json| crate::json_to_napi(env, &__json),
                            )
                        },
                    )
                };

                (
                    quote! { ::core::result::Result<#u_ok, crate::PactumBindError> },
                    quote! {
                        #(#uniffi_pre_calls)*
                        let __res = #call_expr;
                        #u_map
                    },
                    n_unit,
                    n_sync,
                    n_async,
                )
            } else if is_unit_type(ret_ty) {
                (
                    quote! { () },
                    quote! {
                        #(#uniffi_pre_calls)*
                        #call_expr;
                    },
                    true,
                    quote! {
                        #(#napi_decodes)*
                        #call_expr;
                        ::core::result::Result::Ok(())
                    },
                    quote! {
                        #(#napi_decodes)*
                        env.spawn_future(async move {
                            #call_expr;
                            ::core::result::Result::Ok(())
                        })
                    },
                )
            } else if is_field_issue(ret_ty) {
                (
                    quote! { crate::PactumIssue },
                    quote! {
                        #(#uniffi_pre_calls)*
                        crate::PactumIssue::from(#call_expr)
                    },
                    false,
                    quote! {
                        #(#napi_decodes)*
                        let __val = #call_expr;
                        let __json = ::pactum::__serde_json::to_value(&__val)
                            .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                        crate::json_to_napi(env, &__json)
                    },
                    quote! {
                        #(#napi_decodes)*
                        env.spawn_future_with_callback(
                            async move {
                                let __val = #call_expr;
                                ::pactum::__serde_json::to_value(&__val)
                                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))
                            },
                            |env, __json| crate::json_to_napi(env, &__json),
                        )
                    },
                )
            } else if is_vec_field_issue(ret_ty) {
                (
                    quote! { ::std::vec::Vec<crate::PactumIssue> },
                    quote! {
                        #(#uniffi_pre_calls)*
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
                    quote! {
                        #(#napi_decodes)*
                        env.spawn_future_with_callback(
                            async move {
                                let __val = #call_expr;
                                ::pactum::__serde_json::to_value(&__val)
                                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))
                            },
                            |env, __json| crate::json_to_napi(env, &__json),
                        )
                    },
                )
            } else {
                (
                    quote! { #ret_ty },
                    quote! {
                        #(#uniffi_pre_calls)*
                        #call_expr
                    },
                    false,
                    quote! {
                        #(#napi_decodes)*
                        let __val = #call_expr;
                        let __json = ::pactum::__serde_json::to_value(&__val)
                            .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                        crate::json_to_napi(env, &__json)
                    },
                    quote! {
                        #(#napi_decodes)*
                        env.spawn_future_with_callback(
                            async move {
                                let __val = #call_expr;
                                ::pactum::__serde_json::to_value(&__val)
                                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))
                            },
                            |env, __json| crate::json_to_napi(env, &__json),
                        )
                    },
                )
            }
        }
    };

    let uniffi_fn_item = if is_async {
        quote! {
            #[allow(unexpected_cfgs)]
            #[cfg(feature = "uniffi")]
            #[::uniffi::export(name = #fn_name_str)]
            pub async fn #uniffi_fn(#(#uniffi_params),*) -> #uniffi_ret {
                #uniffi_body
            }
        }
    } else {
        quote! {
            #[allow(unexpected_cfgs)]
            #[cfg(feature = "uniffi")]
            #[::uniffi::export(name = #fn_name_str)]
            pub fn #uniffi_fn(#(#uniffi_params),*) -> #uniffi_ret {
                #uniffi_body
            }
        }
    };

    let napi_fn_item = if is_async {
        if napi_returns_unit {
            quote! {
                #[cfg(feature = "napi")]
                #[::napi_derive::napi]
                pub fn #napi_fn<'env>(
                    env: &'env ::napi::Env,
                    #(#napi_params),*
                ) -> ::napi::Result<::napi::bindgen_prelude::PromiseRaw<'env, ()>> {
                    #napi_async_body
                }
            }
        } else {
            quote! {
                #[cfg(feature = "napi")]
                #[::napi_derive::napi]
                pub fn #napi_fn<'env>(
                    env: &'env ::napi::Env,
                    #(#napi_params),*
                ) -> ::napi::Result<::napi::bindgen_prelude::PromiseRaw<'env, ::napi::bindgen_prelude::Unknown<'env>>> {
                    #napi_async_body
                }
            }
        }
    } else {
        let needs_env = !napi_params.is_empty() || !napi_returns_unit;
        match (needs_env, napi_returns_unit) {
            (false, true) => quote! {
                #[cfg(feature = "napi")]
                #[::napi_derive::napi]
                pub fn #napi_fn() -> ::napi::Result<()> {
                    #napi_sync_body
                }
            },
            (true, true) => quote! {
                #[cfg(feature = "napi")]
                #[::napi_derive::napi]
                pub fn #napi_fn<'env>(
                    env: &'env ::napi::Env,
                    #(#napi_params),*
                ) -> ::napi::Result<()> {
                    #napi_sync_body
                }
            },
            (true, false) => quote! {
                #[cfg(feature = "napi")]
                #[::napi_derive::napi]
                pub fn #napi_fn<'env>(
                    env: &'env ::napi::Env,
                    #(#napi_params),*
                ) -> ::napi::Result<::napi::bindgen_prelude::Unknown<'env>> {
                    #napi_sync_body
                }
            },
            (false, false) => unreachable!("non-unit return always needs env"),
        }
    };

    Ok(quote! {
        #cfg
        #item

        #cfg
        #uniffi_fn_item

        #cfg
        #[allow(unexpected_cfgs)]
        mod #napi_mod {
            use super::*;
            #napi_fn_item
        }
        #cfg
        #[allow(unused_imports)]
        pub use #napi_mod::*;
    })
}

fn expand_trait(opts: ExportOpts, mut item: ItemTrait) -> Result<TokenStream> {
    if opts.reply_enum.is_some()
        || opts.resolver.is_some()
        || !opts.scopes.is_empty()
        || opts.max_frame_bytes != DEFAULT_MAX_FRAME_BYTES
    {
        return Err(Error::new_spanned(
            &item.ident,
            "#[export] on traits only supports `feature = \"...\"`",
        ));
    }
    if !item.generics.params.is_empty() {
        return Err(Error::new_spanned(
            &item.generics,
            "#[export] traits cannot have generic parameters",
        ));
    }

    let cfg = cfg_for_feature(opts.feature.as_deref());
    let vis = &item.vis;
    let trait_ident = &item.ident;
    let snake = trait_ident.to_string().to_snake_case();

    let has_send = item.supertraits.iter().any(|b| {
        matches!(b, TypeParamBound::Trait(tb) if tb.path.segments.last().is_some_and(|s| s.ident == "Send"))
    });
    let has_sync = item.supertraits.iter().any(|b| {
        matches!(b, TypeParamBound::Trait(tb) if tb.path.segments.last().is_some_and(|s| s.ident == "Sync"))
    });
    if !has_send {
        item.supertraits.push(syn::parse_quote!(::core::marker::Send));
    }
    if !has_sync {
        item.supertraits.push(syn::parse_quote!(::core::marker::Sync));
    }

    let mut has_async = false;
    let mut all_async = true;
    let mut uniffi_methods = Vec::new();
    let mut adapter_methods = Vec::new();
    let mut napi_fields = Vec::new();
    let mut napi_binds = Vec::new();
    let mut napi_methods = Vec::new();

    for ti in &item.items {
        let TraitItem::Fn(method) = ti else {
            return Err(Error::new_spanned(
                ti,
                "#[export] traits only support methods",
            ));
        };
        if !method.sig.generics.params.is_empty() {
            return Err(Error::new_spanned(
                &method.sig.generics,
                "#[export] trait methods cannot have generic parameters",
            ));
        }
        let m_async = method.sig.asyncness.is_some();
        if m_async {
            has_async = true;
        } else {
            all_async = false;
        }
        let m_ident = &method.sig.ident;
        let m_snake = m_ident.to_string();
        let m_camel = m_snake.to_lower_camel_case();

        let mut has_receiver = false;
        let mut uniffi_sig_params = Vec::new();
        let mut adapter_args = Vec::new();
        let mut orig_params = Vec::new();
        let mut napi_json_args = Vec::new();

        for arg in &method.sig.inputs {
            match arg {
                FnArg::Receiver(r) => {
                    if !matches!(r.kind, ::syn::ReceiverKind::Reference(_, _, None)) {
                        return Err(Error::new_spanned(
                            r,
                            "#[export] trait methods must take `&self`",
                        ));
                    }
                    has_receiver = true;
                    uniffi_sig_params.push(quote! { &self });
                    orig_params.push(quote! { &self });
                }
                FnArg::Typed(pat_ty) => {
                    let Pat::Ident(pat_ident) = &*pat_ty.pat else {
                        return Err(Error::new_spanned(
                            &pat_ty.pat,
                            "#[export] trait method parameters must be simple identifiers",
                        ));
                    };
                    let arg_ident = &pat_ident.ident;
                    let ty = &pat_ty.ty;
                    orig_params.push(quote! { #arg_ident: #ty });

                    let (uniffi_ty, to_owned_expr, is_ref) = match &**ty {
                        Type::Reference(ref_ty) => {
                            if ref_ty.mutability.is_some() {
                                return Err(Error::new_spanned(
                                    ref_ty,
                                    "#[export] trait method parameters cannot use &mut",
                                ));
                            }
                            match &*ref_ty.elem {
                                Type::Path(p) if p.path.is_ident("str") => (
                                    quote!(::std::string::String),
                                    quote!(#arg_ident.to_string()),
                                    true,
                                ),
                                Type::Slice(slice_ty) => {
                                    let elem = &slice_ty.elem;
                                    (
                                        quote!(::std::vec::Vec<#elem>),
                                        quote!(#arg_ident.to_vec()),
                                        true,
                                    )
                                }
                                other => (quote!(#other), quote!(#arg_ident.clone()), true),
                            }
                        }
                        other => (quote!(#other), quote!(#arg_ident), false),
                    };

                    uniffi_sig_params.push(quote! { #arg_ident: #uniffi_ty });
                    adapter_args.push(to_owned_expr);
                    if is_ref {
                        napi_json_args.push(quote! { #arg_ident });
                    } else {
                        napi_json_args.push(quote! { &#arg_ident });
                    }
                }
            }
        }
        if !has_receiver {
            return Err(Error::new_spanned(
                &method.sig,
                "#[export] trait methods must take `&self`",
            ));
        }

        let async_kw = if m_async { quote!(async) } else { quote!() };
        let await_tok = if m_async { quote!(.await) } else { quote!() };

        let (uniffi_ret, adapter_ret, adapter_map, napi_ret, napi_call) = match &method.sig.output {
            ReturnType::Default => (
                quote! {},
                quote! {},
                quote! { self.0.#m_ident(#(#adapter_args),*)#await_tok },
                quote! {},
                quote! {
                    let () = crate::call_js_async_method::<()>(
                        &self.#m_ident,
                        vec![#(::pactum::__serde_json::to_value(#napi_json_args).expect("serialize arg")),*],
                    )
                    .await
                    .unwrap_or_else(|err| panic!("JS resolver `{}` failed: {err}", #m_snake));
                },
            ),
            ReturnType::Type(_, ret_ty) => {
                if let Some(ok_ty) = split_pactum_result(ret_ty) {
                    let (u_ok, a_map) = if is_unit_type(&ok_ty) {
                        (
                            quote! { () },
                            quote! { self.0.#m_ident(#(#adapter_args),*)#await_tok.map_err(::pactum::Error::from) },
                        )
                    } else if is_field_issue(&ok_ty) {
                        (
                            quote! { crate::PactumIssue },
                            quote! {
                                self.0.#m_ident(#(#adapter_args),*)#await_tok
                                    .map(::pactum::FieldIssue::from)
                                    .map_err(::pactum::Error::from)
                            },
                        )
                    } else if is_vec_field_issue(&ok_ty) {
                        (
                            quote! { ::std::vec::Vec<crate::PactumIssue> },
                            quote! {
                                self.0.#m_ident(#(#adapter_args),*)#await_tok
                                    .map(|v| v.into_iter().map(::pactum::FieldIssue::from).collect())
                                    .map_err(::pactum::Error::from)
                            },
                        )
                    } else {
                        (
                            quote! { #ok_ty },
                            quote! { self.0.#m_ident(#(#adapter_args),*)#await_tok.map_err(::pactum::Error::from) },
                        )
                    };
                    (
                        quote! { -> ::core::result::Result<#u_ok, crate::PactumBindError> },
                        quote! { -> #ret_ty },
                        a_map,
                        quote! { -> #ret_ty },
                        quote! {
                            let mut __args = ::std::vec::Vec::new();
                            #(
                                __args.push(
                                    ::pactum::__serde_json::to_value(#napi_json_args)
                                        .map_err(|err| ::pactum::Error::host("JS_RESOLVER_ENCODE", err.to_string()))?,
                                );
                            )*
                            crate::call_js_async_method::<#ok_ty>(&self.#m_ident, __args).await
                        },
                    )
                } else if is_field_issue(ret_ty) {
                    (
                        quote! { -> crate::PactumIssue },
                        quote! { -> #ret_ty },
                        quote! { ::pactum::FieldIssue::from(self.0.#m_ident(#(#adapter_args),*)#await_tok) },
                        quote! { -> #ret_ty },
                        quote! {
                            crate::call_js_async_method::<#ret_ty>(
                                &self.#m_ident,
                                vec![#(::pactum::__serde_json::to_value(#napi_json_args).expect("serialize arg")),*],
                            )
                            .await
                            .unwrap_or_else(|err| panic!("JS resolver `{}` failed: {err}", #m_snake))
                        },
                    )
                } else if is_vec_field_issue(ret_ty) {
                    (
                        quote! { -> ::std::vec::Vec<crate::PactumIssue> },
                        quote! { -> #ret_ty },
                        quote! {
                            self.0.#m_ident(#(#adapter_args),*)#await_tok
                                .into_iter()
                                .map(::pactum::FieldIssue::from)
                                .collect()
                        },
                        quote! { -> #ret_ty },
                        quote! {
                            crate::call_js_async_method::<#ret_ty>(
                                &self.#m_ident,
                                vec![#(::pactum::__serde_json::to_value(#napi_json_args).expect("serialize arg")),*],
                            )
                            .await
                            .unwrap_or_else(|err| panic!("JS resolver `{}` failed: {err}", #m_snake))
                        },
                    )
                } else {
                    (
                        quote! { -> #ret_ty },
                        quote! { -> #ret_ty },
                        quote! { self.0.#m_ident(#(#adapter_args),*)#await_tok },
                        quote! { -> #ret_ty },
                        quote! {
                            crate::call_js_async_method::<#ret_ty>(
                                &self.#m_ident,
                                vec![#(::pactum::__serde_json::to_value(#napi_json_args).expect("serialize arg")),*],
                            )
                            .await
                            .unwrap_or_else(|err| panic!("JS resolver `{}` failed: {err}", #m_snake))
                        },
                    )
                }
            }
        };

        uniffi_methods.push(quote! {
            #async_kw fn #m_ident(#(#uniffi_sig_params),*) #uniffi_ret;
        });
        adapter_methods.push(quote! {
            #async_kw fn #m_ident(#(#orig_params),*) #adapter_ret {
                #adapter_map
            }
        });
        napi_fields.push(quote! {
            #m_ident: crate::PactumJsMethod,
        });
        napi_binds.push(quote! {
            #m_ident: crate::bind_js_method(env, &__obj, #m_camel, #m_snake)?,
        });
        napi_methods.push(quote! {
            #async_kw fn #m_ident(#(#orig_params),*) #napi_ret {
                #napi_call
            }
        });
    }

    let rust_async_attr = if has_async {
        quote! {
            #[cfg_attr(not(target_arch = "wasm32"), ::pactum::__async_trait::async_trait)]
            #[cfg_attr(target_arch = "wasm32", ::pactum::__async_trait::async_trait(?Send))]
        }
    } else {
        TokenStream::new()
    };
    let uniffi_async_attr = if has_async {
        quote! {
            #[cfg_attr(not(target_arch = "wasm32"), ::async_trait::async_trait)]
            #[cfg_attr(target_arch = "wasm32", ::async_trait::async_trait(?Send))]
        }
    } else {
        TokenStream::new()
    };

    let uniffi_export_mod = format_ident!("__pactum_uniffi_export_{snake}");
    let uniffi_mod = format_ident!("__pactum_uniffi_trait_{snake}");
    let adapter_ident = format_ident!("{trait_ident}Adapter");
    let uniffi_alias = format_ident!("{trait_ident}_pactum_uniffi");
    let from_uniffi_fn = format_ident!("{trait_ident}_pactum_from_uniffi");

    let napi_mod = format_ident!("__pactum_napi_trait_{snake}");
    let napi_struct = format_ident!("{trait_ident}Napi");
    let from_napi_fn = format_ident!("{trait_ident}_pactum_from_napi");

    let napi_tokens = if all_async {
        quote! {
            #cfg
            #[allow(unexpected_cfgs)]
            #[doc(hidden)]
            mod #napi_mod {
                #[allow(unused_imports)]
                use super::*;

                #[cfg(feature = "napi")]
                struct #napi_struct {
                    #(#napi_fields)*
                }

                #[cfg(feature = "napi")]
                #rust_async_attr
                impl super::#trait_ident for #napi_struct {
                    #(#napi_methods)*
                }

                #[cfg(feature = "napi")]
                pub fn #from_napi_fn(
                    env: &::napi::Env,
                    val: ::napi::bindgen_prelude::Unknown<'_>,
                ) -> ::napi::Result<::std::sync::Arc<dyn super::#trait_ident>> {
                    use ::napi::bindgen_prelude::{FromNapiValue, Object, ValueType};
                    use ::napi::JsValue as _;
                    if !matches!(val.get_type()?, ValueType::Object) || val.is_array()? {
                        return ::core::result::Result::Err(::napi::Error::from_reason(
                            "expected JS resolver object",
                        ));
                    }
                    let __obj: Object<'_> =
                        unsafe { FromNapiValue::from_napi_value(env.raw(), val.raw())? };
                    ::core::result::Result::Ok(::std::sync::Arc::new(#napi_struct {
                        #(#napi_binds)*
                    }))
                }
            }

            #cfg
            #[doc(hidden)]
            #[allow(unused_imports)]
            #vis use #napi_mod::*;
        }
    } else {
        quote! {
            #cfg
            #[allow(unexpected_cfgs)]
            #[doc(hidden)]
            mod #napi_mod {
                #[allow(unused_imports)]
                use super::*;

                #[cfg(feature = "napi")]
                #[allow(non_snake_case)]
                pub fn #from_napi_fn(
                    _env: &::napi::Env,
                    _val: ::napi::bindgen_prelude::Unknown<'_>,
                ) -> ::napi::Result<::std::sync::Arc<dyn super::#trait_ident>> {
                    ::core::result::Result::Err(::napi::Error::from_reason(
                        "NAPI trait adapters require all trait methods to be async",
                    ))
                }
            }

            #cfg
            #[doc(hidden)]
            #[allow(unused_imports)]
            #vis use #napi_mod::*;
        }
    };

    Ok(quote! {
        #cfg
        #rust_async_attr
        #item

        #cfg
        #[allow(unexpected_cfgs)]
        #[doc(hidden)]
        #vis mod #uniffi_export_mod {
            #[allow(unused_imports)]
            use super::*;

            #[cfg(feature = "uniffi")]
            #[doc(hidden)]
            pub mod #uniffi_mod {
                use super::*;

                #[::uniffi::export(with_foreign)]
                #uniffi_async_attr
                pub trait #trait_ident: ::core::marker::Send + ::core::marker::Sync {
                    #(#uniffi_methods)*
                }

                pub struct #adapter_ident(pub ::std::sync::Arc<dyn #trait_ident>);

                #rust_async_attr
                impl super::super::#trait_ident for #adapter_ident {
                    #(#adapter_methods)*
                }
            }

            #[cfg(feature = "uniffi")]
            #[doc(hidden)]
            #[allow(non_camel_case_types)]
            pub type #uniffi_alias = dyn #uniffi_mod::#trait_ident;

            #[cfg(feature = "uniffi")]
            #[doc(hidden)]
            #[allow(non_snake_case)]
            pub fn #from_uniffi_fn(
                inner: ::std::sync::Arc<#uniffi_alias>,
            ) -> ::std::sync::Arc<dyn super::#trait_ident> {
                ::std::sync::Arc::new(#uniffi_mod::#adapter_ident(inner))
            }
        }

        #cfg
        #[doc(hidden)]
        #[allow(unused_imports)]
        #vis use #uniffi_export_mod::*;

        #napi_tokens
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
