use std::collections::HashSet;

use heck::{ToSnakeCase, ToUpperCamelCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::{Error, Fields, Ident, ItemEnum, ItemStruct, Path, Result, Visibility};

use super::{
    cfg_for_feature, companion_path, parse_reply, reply_short_name, ExportOpts, ExportScopeOpt,
};

fn has_model_derive(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if attr.path().is_ident("derive") {
            let Ok(metas) = attr.parse_args_with(
                syn::punctuated::Punctuated::<Path, syn::Token![,]>::parse_terminated,
            ) else {
                return false;
            };
            return metas.iter().any(|p| {
                p.segments
                    .last()
                    .is_some_and(|s| s.ident == "Model" || s.ident == "PactumModel")
            });
        }
        false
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

fn cfg_for_features(a: Option<&str>, b: Option<&str>) -> TokenStream {
    match (a, b) {
        (None, None) => quote! {},
        (Some(f), None) | (None, Some(f)) => quote! { #[cfg(feature = #f)] },
        (Some(f1), Some(f2)) if f1 == f2 => quote! { #[cfg(feature = #f1)] },
        (Some(f1), Some(f2)) => quote! { #[cfg(all(feature = #f1, feature = #f2))] },
    }
}

#[allow(clippy::too_many_lines)]
fn scoped_and_async_model_fns(vis: &Visibility, name: &Ident, opts: &ExportOpts) -> TokenStream {
    let snake = name.unraw().to_string().to_snake_case();
    let max_frame_bytes = opts.max_frame_bytes;
    let item_feature = opts.feature.as_deref();
    let mut out = TokenStream::new();

    if let Some(res_path) = &opts.resolver {
        let cfg = cfg_for_feature(item_feature);
        out.extend(emit_async_model_fns(
            vis,
            name,
            &snake,
            None,
            &quote! { () },
            res_path,
            max_frame_bytes,
            &cfg,
        ));
    }

    for sc in &opts.scopes {
        let s_snake = sc.name.to_string().to_snake_case();
        let scope_ty = scope_marker_type(name, sc);
        let cfg = cfg_for_features(item_feature, sc.feature.as_deref());

        let validate_fn = format_ident!("validate_{snake}_{s_snake}");
        let validate_with_fn = format_ident!("validate_{snake}_{s_snake}_with");
        let decode_fn = format_ident!("decode_{snake}_{s_snake}");
        let decode_with_fn = format_ident!("decode_{snake}_{s_snake}_with");
        let encode_fn = format_ident!("encode_{snake}_{s_snake}");
        let encode_with_fn = format_ident!("encode_{snake}_{s_snake}_with");

        let validate_host = format_ident!("{validate_fn}_host");
        let decode_host = format_ident!("{decode_fn}_host");
        let encode_host = format_ident!("{encode_fn}_host");

        out.extend(quote! {
            #cfg
            #vis fn #validate_fn(value: #name) -> ::core::result::Result<#name, ::pactum::Error> {
                ::pactum::validate_model_scoped::<#scope_ty, #name>(value)
            }

            #cfg
            #vis fn #validate_with_fn(
                value: #name,
                ctx: &::pactum::ValidationContext,
            ) -> ::core::result::Result<#name, ::pactum::Error> {
                ::pactum::validate_model_scoped_with::<#scope_ty, #name>(value, ctx)
            }

            #cfg
            #vis fn #decode_fn(
                bytes: &[u8],
                format: ::pactum::Format,
            ) -> ::core::result::Result<#name, ::pactum::Error> {
                ::pactum::decode_scoped::<#scope_ty, #name>(bytes, format, #max_frame_bytes)
            }

            #cfg
            #vis fn #decode_with_fn(
                bytes: &[u8],
                format: ::pactum::Format,
                ctx: &::pactum::ValidationContext,
            ) -> ::core::result::Result<#name, ::pactum::Error> {
                ::pactum::decode_scoped_with::<#scope_ty, #name>(bytes, format, #max_frame_bytes, ctx)
            }

            #cfg
            #vis fn #encode_fn(
                value: #name,
                format: ::pactum::Format,
            ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
                ::pactum::encode_scoped::<#scope_ty, #name>(value, format, #max_frame_bytes)
            }

            #cfg
            #vis fn #encode_with_fn(
                value: #name,
                format: ::pactum::Format,
                ctx: &::pactum::ValidationContext,
            ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
                ::pactum::encode_scoped_with::<#scope_ty, #name>(value, format, #max_frame_bytes, ctx)
            }

            #cfg
            #[allow(unexpected_cfgs)]
            #[cfg(feature = "boltffi")]
            #[::boltffi::export]
            pub fn #validate_host(value: #name) -> ::core::result::Result<#name, crate::PactumBindError> {
                ::core::result::Result::Ok(#validate_fn(value)?)
            }

            #cfg
            #[allow(unexpected_cfgs)]
            #[cfg(feature = "boltffi")]
            #[::boltffi::export]
            pub fn #decode_host(
                bytes: &[u8],
                format: crate::HostFormat,
            ) -> ::core::result::Result<#name, crate::PactumBindError> {
                ::core::result::Result::Ok(#decode_fn(bytes, format.into())?)
            }

            #cfg
            #[allow(unexpected_cfgs)]
            #[cfg(feature = "boltffi")]
            #[::boltffi::export]
            pub fn #encode_host(
                value: #name,
                format: crate::HostFormat,
            ) -> ::core::result::Result<::std::vec::Vec<u8>, crate::PactumBindError> {
                ::core::result::Result::Ok(#encode_fn(value, format.into())?)
            }
        });

        if let Some(res_path) = &sc.resolver {
            out.extend(emit_async_model_fns(
                vis,
                name,
                &snake,
                Some(&s_snake),
                &scope_ty,
                res_path,
                max_frame_bytes,
                &cfg,
            ));
        }
    }

    out
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn emit_async_model_fns(
    vis: &Visibility,
    name: &Ident,
    snake: &str,
    scope_snake: Option<&str>,
    scope_ty: &TokenStream,
    res_path: &Path,
    max_frame_bytes: usize,
    cfg: &TokenStream,
) -> TokenStream {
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

    let res_boltffi = companion_path(res_path, "pactum_boltffi");
    let from_boltffi = companion_path(res_path, "pactum_from_boltffi");

    quote! {
        #cfg
        #vis async fn #validate_fn<R: #res_path + ?::core::marker::Sized + ::core::marker::Sync>(
            value: #name,
            resolver: &R,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::validate_model_async_in::<#scope_ty, #name, R>(value, resolver).await
        }

        #cfg
        #vis async fn #validate_with_fn<R: #res_path + ?::core::marker::Sized + ::core::marker::Sync>(
            value: #name,
            ctx: &::pactum::ValidationContext,
            resolver: &R,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::validate_model_async_in_with::<#scope_ty, #name, R>(value, ctx, resolver).await
        }

        #cfg
        #vis async fn #decode_fn<R: #res_path + ?::core::marker::Sized + ::core::marker::Sync>(
            bytes: &[u8],
            format: ::pactum::Format,
            resolver: &R,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode_async_in::<#scope_ty, #name, R>(bytes, format, #max_frame_bytes, resolver).await
        }

        #cfg
        #vis async fn #decode_with_fn<R: #res_path + ?::core::marker::Sized + ::core::marker::Sync>(
            bytes: &[u8],
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
            resolver: &R,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode_async_in_with::<#scope_ty, #name, R>(bytes, format, #max_frame_bytes, ctx, resolver).await
        }

        #cfg
        #[allow(unexpected_cfgs)]
        #[cfg(feature = "boltffi")]
        #[::boltffi::export]
        pub async fn #validate_host(
            value: #name,
            resolver: impl #res_boltffi,
        ) -> ::core::result::Result<#name, crate::PactumBindError> {
            let __res = #from_boltffi(resolver);
            ::core::result::Result::Ok(#validate_fn(value, &__res).await?)
        }

        #cfg
        #[allow(unexpected_cfgs)]
        #[cfg(feature = "boltffi")]
        #[::boltffi::export]
        pub async fn #decode_host(
            bytes: ::std::vec::Vec<u8>,
            format: crate::HostFormat,
            resolver: impl #res_boltffi,
        ) -> ::core::result::Result<#name, crate::PactumBindError> {
            let __res = #from_boltffi(resolver);
            ::core::result::Result::Ok(#decode_fn(&bytes, format.into(), &__res).await?)
        }
    }
}

pub(crate) fn expand_struct(mut item: ItemStruct, opts: &ExportOpts) -> Result<TokenStream> {
    if let Some(re) = &opts.reply_enum {
        return Err(Error::new_spanned(
            re,
            "`reply_enum` is only supported on command enums",
        ));
    }
    if !item.generics.params.is_empty() {
        return Err(Error::new_spanned(
            &item.generics,
            "#[export] structs cannot have generic parameters",
        ));
    }

    let max_frame_bytes = opts.max_frame_bytes;
    let cfg = cfg_for_feature(opts.feature.as_deref());
    push_forwarded_pactum_attrs(&mut item.attrs, opts);

    let vis = &item.vis;
    let name = &item.ident;
    let snake = name.unraw().to_string().to_snake_case();
    let validate_fn = format_ident!("validate_{snake}");
    let validate_with_fn = format_ident!("validate_{snake}_with");
    let decode_fn = format_ident!("decode_{snake}");
    let encode_fn = format_ident!("encode_{snake}");
    let decode_with_fn = format_ident!("decode_{snake}_with");
    let encode_with_fn = format_ident!("encode_{snake}_with");
    let is_unit = matches!(item.fields, Fields::Unit);
    let host = if is_unit {
        TokenStream::new()
    } else {
        host_fns(&cfg, name, &validate_fn, &decode_fn, &encode_fn)
    };
    let extra = scoped_and_async_model_fns(vis, name, opts);
    let item_tokens = match &item.fields {
        Fields::Unnamed(u) if u.unnamed.len() == 1 => {
            let inner_ty = &u.unnamed[0].ty;
            quote! {
                #cfg
                #[allow(unexpected_cfgs)]
                #item

                #cfg
                #[allow(unexpected_cfgs)]
                #[cfg(feature = "boltffi")]
                ::boltffi::custom_type!(
                    pub #name,
                    remote = #name,
                    repr = #inner_ty,
                    into_ffi = |v: &#name| ::core::clone::Clone::clone(&v.0),
                    try_from_ffi = |v: #inner_ty| ::core::result::Result::<#name, ::boltffi::CustomTypeConversionError>::Ok(#name(v)),
                );
            }
        }
        Fields::Unit => quote! {
            #cfg
            #[allow(unexpected_cfgs)]
            #item
        },
        _ => quote! {
            #cfg
            #[allow(unexpected_cfgs)]
            #[cfg_attr(feature = "boltffi", ::boltffi::data)]
            #item
        },
    };
    Ok(quote! {
        #item_tokens

        #cfg
        #vis fn #validate_fn(value: #name) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::validate_model(value)
        }

        #cfg
        #vis fn #validate_with_fn(
            value: #name,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::validate_model_with(value, ctx)
        }

        #cfg
        #vis fn #decode_fn(
            bytes: &[u8],
            format: ::pactum::Format,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode::<#name>(bytes, format, #max_frame_bytes)
        }

        #cfg
        #vis fn #encode_fn(
            value: #name,
            format: ::pactum::Format,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode(value, format, #max_frame_bytes)
        }

        #cfg
        #vis fn #decode_with_fn(
            bytes: &[u8],
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode_with::<#name>(bytes, format, #max_frame_bytes, ctx)
        }

        #cfg
        #vis fn #encode_with_fn(
            value: #name,
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode_with(value, format, #max_frame_bytes, ctx)
        }

        #host
        #extra
    })
}

#[allow(clippy::too_many_lines)]
pub(crate) fn expand_enum(mut item: ItemEnum, opts: &ExportOpts) -> Result<TokenStream> {
    if !item.generics.params.is_empty() {
        return Err(Error::new_spanned(
            &item.generics,
            "#[export] enums cannot have generic parameters",
        ));
    }
    push_forwarded_pactum_attrs(&mut item.attrs, opts);
    let vis = &item.vis;
    let name = &item.ident;
    let snake = name.unraw().to_string().to_snake_case();
    let validate_fn = format_ident!("validate_{snake}");
    let validate_with_fn = format_ident!("validate_{snake}_with");
    let decode_fn = format_ident!("decode_{snake}");
    let encode_fn = format_ident!("encode_{snake}");
    let decode_with_fn = format_ident!("decode_{snake}_with");
    let encode_with_fn = format_ident!("encode_{snake}_with");
    let catalog_fn = format_ident!("{snake}_catalog");
    let catalog_host_fn = format_ident!("{snake}_catalog_host");
    let max_frame_bytes = opts.max_frame_bytes;
    let extra = scoped_and_async_model_fns(vis, name, opts);

    let mut commands = Vec::new();
    let mut reply_paths: Vec<(String, Path)> = Vec::new();
    let mut seen_replies = HashSet::new();

    let enum_serde = pactum_syntax::parse_serde_meta(&item.attrs);

    for variant in &item.variants {
        let Some(reply_path) = parse_reply(&variant.attrs)? else {
            continue;
        };
        let reply = reply_short_name(&reply_path);
        let reply_full_key = quote!(#reply_path).to_string().replace(' ', "");
        if seen_replies.insert(reply_full_key) {
            if reply_paths.iter().any(|(existing, _)| existing == &reply) {
                return Err(Error::new_spanned(
                    reply_path,
                    format!("conflicting reply variant name `{reply}` in reply_enum"),
                ));
            }
            reply_paths.push((reply.clone(), reply_path));
        }

        let variant_serde = pactum_syntax::parse_serde_meta(&variant.attrs);
        let raw_vname = variant.ident.unraw().to_string();
        let wire_name = variant_serde
            .rename
            .clone()
            .unwrap_or_else(|| enum_serde.apply_variant_rename_all(&raw_vname));
        let cmd_doc = if let Some(d) = pactum_syntax::extract_doc(&variant.attrs) {
            quote! { ::core::option::Option::Some(#d.to_string()) }
        } else {
            quote! { ::core::option::Option::None }
        };
        let cmd_deprecated = pactum_syntax::is_deprecated(&variant.attrs);
        let emit_field = |fname: String, f: &syn::Field, container_def: bool| {
            let f_serde = pactum_syntax::parse_serde_meta(&f.attrs);
            if f_serde.skip {
                return None;
            }
            let t = &f.ty;
            let ty = quote!(#t).to_string().replace(' ', "");
            let optional = pactum_syntax::is_option_type(t)
                || f_serde.skip_serializing_if
                || f_serde.default
                || container_def;
            let flatten = f_serde.flatten;
            let f_doc = if let Some(d) = pactum_syntax::extract_doc(&f.attrs) {
                quote! { ::core::option::Option::Some(#d.to_string()) }
            } else {
                quote! { ::core::option::Option::None }
            };
            let f_deprecated = pactum_syntax::is_deprecated(&f.attrs);
            Some(quote! {
                ::pactum::FieldSchema {
                    name: #fname.to_string(),
                    type_name: #ty.to_string(),
                    optional: #optional,
                    ts_type: ::core::option::Option::None,
                    doc: #f_doc,
                    deprecated: #f_deprecated,
                    flatten: #flatten,
                    normalizers: ::std::vec::Vec::new(),
                    invariants: ::std::vec::Vec::new(),
                    items: ::core::option::Option::None,
                    map_keys: ::core::option::Option::None,
                    map_values: ::core::option::Option::None,
                }
            })
        };
        let fields = match &variant.fields {
            Fields::Named(named) => named
                .named
                .iter()
                .filter_map(|f| {
                    let rust_fname = f.ident.as_ref().unwrap().unraw().to_string();
                    let f_serde = pactum_syntax::parse_serde_meta(&f.attrs);
                    let fname = f_serde.rename.clone().unwrap_or_else(|| {
                        variant_serde.apply_variant_field_rename_all(&enum_serde, &rust_fname)
                    });
                    emit_field(fname, f, variant_serde.default)
                })
                .collect::<Vec<_>>(),
            Fields::Unnamed(unnamed) => unnamed
                .unnamed
                .iter()
                .enumerate()
                .filter_map(|(idx, f)| emit_field(format!("field_{idx}"), f, false))
                .collect::<Vec<_>>(),
            Fields::Unit => Vec::new(),
        };
        commands.push(quote! {
            ::pactum::CommandSpec {
                name: #wire_name.to_string(),
                reply: #reply.to_string(),
                doc: #cmd_doc,
                deprecated: #cmd_deprecated,
                fields: ::std::vec![#(#fields),*],
                invariants: ::std::vec::Vec::new(),
            }
        });
    }

    let cfg = cfg_for_feature(opts.feature.as_deref());
    let host = host_fns(&cfg, name, &validate_fn, &decode_fn, &encode_fn);

    let catalog = if commands.is_empty() {
        quote! {}
    } else {
        quote! {
            #cfg
            #vis fn #catalog_fn() -> ::std::vec::Vec<::pactum::CommandSpec> {
                #[allow(unused_imports)]
                use ::pactum::DescribeModel as _;
                let schema = <#name as ::pactum::DescribeModel>::model_schema();
                if !schema.commands.is_empty() {
                    schema.commands
                } else {
                    ::std::vec![#(#commands),*]
                }
            }

            #cfg
            #[allow(unexpected_cfgs)]
            #[cfg(feature = "boltffi")]
            #[::boltffi::export]
            pub fn #catalog_host_fn() -> ::std::vec::Vec<crate::PactumCommandSpec> {
                #catalog_fn()
                    .into_iter()
                    .map(crate::PactumCommandSpec::from)
                    .collect()
            }
        }
    };

    let reply_enum_tokens = if let Some(reply_enum_ident) = &opts.reply_enum {
        if reply_paths.is_empty() {
            return Err(Error::new_spanned(
                reply_enum_ident,
                "reply_enum requires at least one variant with #[reply(...)]",
            ));
        }
        let variants: Vec<_> = reply_paths
            .iter()
            .map(|(rname, rpath)| {
                if rname.is_empty() || rname.contains('<') || rname == "()" {
                    return Err(Error::new_spanned(
                        rpath,
                        "reply_enum requires named struct/enum reply types",
                    ));
                }
                let vident = format_ident!("{rname}");
                Ok(quote! {
                    #[serde(rename_all = "camelCase")]
                    #vident {
                        #[check(nested)]
                        value: #rpath
                    }
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let reply_export_attr = if let Some(feat) = opts.feature.as_deref() {
            quote! { #[::pactum::export(max_frame_bytes = #max_frame_bytes, feature = #feat)] }
        } else {
            quote! { #[::pactum::export(max_frame_bytes = #max_frame_bytes)] }
        };
        quote! {
            #cfg
            #reply_export_attr
            #[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::cmp::PartialEq, ::pactum::__serde::Serialize, ::pactum::__serde::Deserialize, ::pactum::Model)]
            #[serde(tag = "reply", rename_all = "camelCase")]
            #vis enum #reply_enum_ident {
                #(#variants),*
            }
        }
    } else {
        quote! {}
    };

    Ok(quote! {
        #cfg
        #[allow(unexpected_cfgs)]
        #[cfg_attr(feature = "boltffi", ::boltffi::data)]
        #item

        #cfg
        #vis fn #validate_fn(value: #name) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::validate_model(value)
        }

        #cfg
        #vis fn #validate_with_fn(
            value: #name,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::validate_model_with(value, ctx)
        }

        #cfg
        #vis fn #decode_fn(
            bytes: &[u8],
            format: ::pactum::Format,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode::<#name>(bytes, format, #max_frame_bytes)
        }

        #cfg
        #vis fn #encode_fn(
            value: #name,
            format: ::pactum::Format,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode(value, format, #max_frame_bytes)
        }

        #cfg
        #vis fn #decode_with_fn(
            bytes: &[u8],
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<#name, ::pactum::Error> {
            ::pactum::decode_with::<#name>(bytes, format, #max_frame_bytes, ctx)
        }

        #cfg
        #vis fn #encode_with_fn(
            value: #name,
            format: ::pactum::Format,
            ctx: &::pactum::ValidationContext,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::pactum::Error> {
            ::pactum::encode_with(value, format, #max_frame_bytes, ctx)
        }

        #host
        #catalog
        #reply_enum_tokens
        #extra
    })
}

fn host_fns(
    cfg: &TokenStream,
    name: &Ident,
    validate_fn: &Ident,
    decode_fn: &Ident,
    encode_fn: &Ident,
) -> TokenStream {
    let validate_host = format_ident!("{validate_fn}_host");
    let decode_host = format_ident!("{decode_fn}_host");
    let encode_host = format_ident!("{encode_fn}_host");
    quote! {
        #cfg
        #[allow(unexpected_cfgs)]
        #[cfg(feature = "boltffi")]
        #[::boltffi::export]
        pub fn #validate_host(
            value: #name,
        ) -> ::core::result::Result<#name, crate::PactumBindError> {
            ::core::result::Result::Ok(#validate_fn(value)?)
        }

        #cfg
        #[allow(unexpected_cfgs)]
        #[cfg(feature = "boltffi")]
        #[::boltffi::export]
        pub fn #decode_host(
            bytes: &[u8],
            format: crate::HostFormat,
        ) -> ::core::result::Result<#name, crate::PactumBindError> {
            ::core::result::Result::Ok(#decode_fn(bytes, format.into())?)
        }

        #cfg
        #[allow(unexpected_cfgs)]
        #[cfg(feature = "boltffi")]
        #[::boltffi::export]
        pub fn #encode_host(
            value: #name,
            format: crate::HostFormat,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, crate::PactumBindError> {
            ::core::result::Result::Ok(#encode_fn(value, format.into())?)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_cfg_feature(attrs: &[syn::Attribute], expected: &str) -> bool {
        attrs.iter().any(|attr| {
            if !attr.path().is_ident("cfg") {
                return false;
            }
            let rendered = quote!(#attr).to_string();
            rendered.contains(expected)
        })
    }

    #[test]
    fn feature_gates_every_generated_struct_and_resolver_function() {
        let item: ItemStruct = syn::parse_quote! {
            pub struct AdminBody {
                pub email: String,
            }
        };
        let opts = ExportOpts {
            max_frame_bytes: 1_048_576,
            has_custom_max_frame_bytes: false,
            reply_enum: None,
            feature: Some("admin".to_string()),
            resolver: Some(syn::parse_quote!(AdminStore)),
            scopes: vec![ExportScopeOpt {
                name: format_ident!("server"),
                resolver: Some(syn::parse_quote!(ServerStore)),
                feature: Some("server".to_string()),
                scope_type: None,
            }],
        };
        let expanded = expand_struct(item, &opts).unwrap();
        let file: syn::File = syn::parse2(expanded).unwrap();

        let fns: Vec<_> = file
            .items
            .iter()
            .filter_map(|it| match it {
                syn::Item::Fn(f) => Some(f),
                _ => None,
            })
            .collect();
        assert!(
            fns.iter().any(|f| f.sig.ident == "validate_admin_body"),
            "missing validate_admin_body"
        );
        assert!(
            fns.iter().any(|f| f.sig.ident == "validate_admin_body_with"),
            "missing validate_admin_body_with"
        );
        assert!(
            fns.iter().any(|f| f.sig.ident == "validate_admin_body_host"),
            "missing validate_admin_body_host"
        );
        assert!(
            fns.iter().any(|f| f.sig.ident == "encode_admin_body_host"),
            "missing encode_admin_body_host"
        );
        assert!(
            fns.iter().any(|f| f.sig.ident == "decode_admin_body_async_host"),
            "missing decode_admin_body_async_host"
        );
        assert!(
            fns.iter().any(|f| f.sig.ident == "decode_admin_body_server_async_host"),
            "missing decode_admin_body_server_async_host"
        );
        for f in &fns {
            assert!(
                has_cfg_feature(&f.attrs, "\"admin\""),
                "generated fn `{}` is missing #[cfg(feature = \"admin\")]: {:?}",
                f.sig.ident,
                f.attrs
            );
            if f.sig.ident.to_string().contains("_server") {
                assert!(
                    has_cfg_feature(&f.attrs, "\"server\""),
                    "scoped fn `{}` is missing server feature gate",
                    f.sig.ident
                );
            }
        }
    }

    #[test]
    fn feature_gates_every_generated_enum_and_catalog_function() {
        let item: ItemEnum = syn::parse_quote! {
            pub enum AdminCmd {
                #[reply(OkView)]
                Ping,
            }
        };
        let opts = ExportOpts {
            max_frame_bytes: 1_048_576,
            has_custom_max_frame_bytes: false,
            reply_enum: Some(format_ident!("AdminReply")),
            resolver: None,
            feature: Some("admin".to_string()),
            scopes: Vec::new(),
        };
        let expanded = expand_enum(item, &opts).unwrap();
        let file: syn::File = syn::parse2(expanded).unwrap();

        let fns: Vec<_> = file
            .items
            .iter()
            .filter_map(|it| match it {
                syn::Item::Fn(f) => Some(f),
                _ => None,
            })
            .collect();
        assert!(fns.iter().any(|f| f.sig.ident == "validate_admin_cmd"));
        assert!(fns.iter().any(|f| f.sig.ident == "validate_admin_cmd_with"));
        assert!(fns.iter().any(|f| f.sig.ident == "validate_admin_cmd_host"));
        assert!(fns.iter().any(|f| f.sig.ident == "encode_admin_cmd_host"));
        assert!(fns.iter().any(|f| f.sig.ident == "admin_cmd_catalog"));
        assert!(fns.iter().any(|f| f.sig.ident == "admin_cmd_catalog_host"));
        for f in &fns {
            assert!(
                has_cfg_feature(&f.attrs, "\"admin\""),
                "generated enum fn `{}` is missing #[cfg(feature = \"admin\")]",
                f.sig.ident
            );
        }
    }
}
