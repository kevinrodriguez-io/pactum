use heck::ToSnakeCase;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::{
    Error, FnArg, GenericArgument, Ident, ItemFn, Pat, Path, PathArguments, Result, ReturnType,
    Type, TypeParamBound,
};

use super::{cfg_for_feature, companion_path, ExportOpts};

fn is_auto_marker_trait(path: &Path) -> bool {
    path.segments
        .last()
        .is_some_and(|s| matches!(s.ident.to_string().as_str(), "Send" | "Sync" | "Unpin"))
}

fn extract_trait_object_param(ty: &Type) -> Option<(Path, bool)> {
    match ty {
        Type::Reference(ref_ty) if ref_ty.mutability.is_none() => {
            if let Type::TraitObject(to) = &*ref_ty.elem {
                for b in &to.bounds {
                    if let TypeParamBound::Trait(tb) = b {
                        if !is_auto_marker_trait(&tb.path) {
                            return Some((tb.path.clone(), false));
                        }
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
                        if !is_auto_marker_trait(&tb.path) {
                            return Some((tb.path.clone(), true));
                        }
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

#[allow(clippy::too_many_lines)]
pub(crate) fn expand_fn(opts: &ExportOpts, item: &ItemFn) -> Result<TokenStream> {
    if opts.reply_enum.is_some()
        || opts.resolver.is_some()
        || !opts.scopes.is_empty()
        || opts.has_custom_max_frame_bytes
    {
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
    let vis = &item.vis;
    let is_async = item.sig.asyncness.is_some();
    let fn_ident = &item.sig.ident;
    let fn_name_str = fn_ident.unraw().to_string();
    let snake = fn_name_str.to_snake_case();
    let uniffi_fn = format_ident!("__pactum_uniffi_{snake}");
    let uniffi_mod = format_ident!("__pactum_uniffi_fn_{snake}");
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
                        let #arg_ident = #from_napi(__pactum_env, #arg_ident)?;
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
                        let __json = crate::napi_to_json(__pactum_env, #arg_ident)?;
                        ::pactum::__serde_json::from_value(__json)
                            .map_err(|err| ::napi::Error::from_reason(err.to_string()))?
                    };
                });
                call_args.push(call_arg);
            }
        }
    }

    let call_expr = if is_async {
        quote! { super::#fn_ident(#(#call_args),*).await }
    } else {
        quote! { super::#fn_ident(#(#call_args),*) }
    };

    let (uniffi_ret, uniffi_body, napi_returns_unit, napi_sync_body, napi_async_body) = match &item
        .sig
        .output
    {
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
                __pactum_env.spawn_future(async move {
                    #call_expr;
                    ::core::result::Result::Ok(())
                })
            },
        ),
        ReturnType::Type(_, ret_ty) => {
            if let Some(ok_ty) = split_pactum_result(ret_ty) {
                let (u_ok, u_map) = if is_unit_type(&ok_ty) {
                    (
                        quote! { () },
                        quote! { __res.map_err(crate::PactumBindError::from) },
                    )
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
                    (
                        quote! { #ok_ty },
                        quote! { __res.map_err(crate::PactumBindError::from) },
                    )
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
                            __pactum_env.spawn_future(async move {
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
                            crate::json_to_napi(__pactum_env, &__json)
                        },
                        quote! {
                            #(#napi_decodes)*
                            __pactum_env.spawn_future_with_callback(
                                async move {
                                    let __val = #call_expr.map_err(crate::pactum_err_to_napi)?;
                                    ::pactum::__serde_json::to_value(&__val)
                                        .map_err(|err| ::napi::Error::from_reason(err.to_string()))
                                },
                                |__cb_env, __json| crate::json_to_napi(__cb_env, &__json),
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
                        __pactum_env.spawn_future(async move {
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
                        crate::json_to_napi(__pactum_env, &__json)
                    },
                    quote! {
                        #(#napi_decodes)*
                        __pactum_env.spawn_future_with_callback(
                            async move {
                                let __val = #call_expr;
                                ::pactum::__serde_json::to_value(&__val)
                                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))
                            },
                            |__cb_env, __json| crate::json_to_napi(__cb_env, &__json),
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
                        crate::json_to_napi(__pactum_env, &__json)
                    },
                    quote! {
                        #(#napi_decodes)*
                        __pactum_env.spawn_future_with_callback(
                            async move {
                                let __val = #call_expr;
                                ::pactum::__serde_json::to_value(&__val)
                                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))
                            },
                            |__cb_env, __json| crate::json_to_napi(__cb_env, &__json),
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
                        crate::json_to_napi(__pactum_env, &__json)
                    },
                    quote! {
                        #(#napi_decodes)*
                        __pactum_env.spawn_future_with_callback(
                            async move {
                                let __val = #call_expr;
                                ::pactum::__serde_json::to_value(&__val)
                                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))
                            },
                            |__cb_env, __json| crate::json_to_napi(__cb_env, &__json),
                        )
                    },
                )
            }
        }
    };

    let uniffi_fn_item = if is_async {
        quote! {
            #[cfg(feature = "uniffi")]
            #[::uniffi::export(name = #fn_name_str)]
            pub async fn #uniffi_fn(#(#uniffi_params),*) -> #uniffi_ret {
                #uniffi_body
            }
        }
    } else {
        quote! {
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
                    __pactum_env: &'env ::napi::Env,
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
                    __pactum_env: &'env ::napi::Env,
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
                    __pactum_env: &'env ::napi::Env,
                    #(#napi_params),*
                ) -> ::napi::Result<()> {
                    #napi_sync_body
                }
            },
            (true, false) => quote! {
                #[cfg(feature = "napi")]
                #[::napi_derive::napi]
                pub fn #napi_fn<'env>(
                    __pactum_env: &'env ::napi::Env,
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
        #[allow(unexpected_cfgs)]
        mod #uniffi_mod {
            #[allow(unused_imports)]
            use super::*;
            #uniffi_fn_item
        }
        #cfg
        #[allow(unused_imports)]
        #vis use #uniffi_mod::*;

        #cfg
        #[allow(unexpected_cfgs)]
        mod #napi_mod {
            #[allow(unused_imports)]
            use super::*;
            #napi_fn_item
        }
        #cfg
        #[allow(unused_imports)]
        #vis use #napi_mod::*;
    })
}

pub(crate) fn is_unit_type(ty: &Type) -> bool {
    matches!(ty, Type::Tuple(t) if t.elems.is_empty())
}

pub(crate) fn is_field_issue(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "FieldIssue")
    )
}

pub(crate) fn is_vec_field_issue(ty: &Type) -> bool {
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

pub(crate) fn split_pactum_result(ty: &Type) -> Option<Type> {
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
    let segs = &err_path.path.segments;
    let is_pactum_err = match segs.len() {
        1 => matches!(
            segs[0].ident.to_string().as_str(),
            "Error" | "PactumError" | "WireError"
        ),
        _ => {
            segs.first().is_some_and(|first| first.ident == "pactum")
                && segs.last().is_some_and(|last| {
                    matches!(
                        last.ident.to_string().as_str(),
                        "Error" | "PactumError" | "WireError"
                    )
                })
        }
    };
    if is_pactum_err {
        Some(ok_ty.clone())
    } else {
        None
    }
}
