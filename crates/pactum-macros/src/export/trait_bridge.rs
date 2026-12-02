use heck::{ToLowerCamelCase, ToSnakeCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::{Error, FnArg, ItemTrait, Pat, Result, ReturnType, TraitItem, Type, TypeParamBound};

use super::function::{is_field_issue, is_unit_type, is_vec_field_issue, split_pactum_result};
use super::{cfg_for_feature, ExportOpts};

#[allow(clippy::too_many_lines, clippy::similar_names)]
pub(crate) fn expand_trait(opts: &ExportOpts, mut item: ItemTrait) -> Result<TokenStream> {
    if opts.reply_enum.is_some()
        || opts.resolver.is_some()
        || !opts.scopes.is_empty()
        || opts.has_custom_max_frame_bytes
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
    let trait_unraw = trait_ident.unraw();
    let snake = trait_unraw.to_string().to_snake_case();

    let has_send = item.supertraits.iter().any(|b| {
        matches!(b, TypeParamBound::Trait(tb) if tb.path.segments.last().is_some_and(|s| s.ident == "Send"))
    });
    let has_sync = item.supertraits.iter().any(|b| {
        matches!(b, TypeParamBound::Trait(tb) if tb.path.segments.last().is_some_and(|s| s.ident == "Sync"))
    });
    if !has_send {
        item.supertraits
            .push(syn::parse_quote!(::core::marker::Send));
    }
    if !has_sync {
        item.supertraits
            .push(syn::parse_quote!(::core::marker::Sync));
    }

    let mut has_method_async = false;
    let mut all_async = true;
    let mut uniffi_methods = Vec::new();
    let mut adapter_methods = Vec::new();
    let mut napi_fields = Vec::new();
    let mut napi_binds = Vec::new();
    let mut napi_methods = Vec::new();

    for ti in &item.items {
        let TraitItem::Fn(method) = ti else {
            return Err(Error::new_spanned(ti, "#[export] traits only support methods"));
        };
        if !method.sig.generics.params.is_empty() {
            return Err(Error::new_spanned(
                &method.sig.generics,
                "#[export] trait methods cannot have generic parameters",
            ));
        }
        let m_async = method.sig.asyncness.is_some();
        if m_async {
            has_method_async = true;
        } else {
            all_async = false;
        }
        let m_ident = &method.sig.ident;
        let m_snake = m_ident.unraw().to_string();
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
                        ::std::vec![#(::pactum::__serde_json::to_value(#napi_json_args).unwrap_or(::pactum::__serde_json::Value::Null)),*],
                    )
                    .await
                    .unwrap_or(());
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
                                ::std::vec![#(::pactum::__serde_json::to_value(#napi_json_args).unwrap_or(::pactum::__serde_json::Value::Null)),*],
                            )
                            .await
                            .unwrap_or_else(|err| ::pactum::FieldIssue::new("body", "JS_RESOLVER_ERROR", err.to_string()))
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
                                ::std::vec![#(::pactum::__serde_json::to_value(#napi_json_args).unwrap_or(::pactum::__serde_json::Value::Null)),*],
                            )
                            .await
                            .unwrap_or_else(|err| ::std::vec![::pactum::FieldIssue::new("body", "JS_RESOLVER_ERROR", err.to_string())])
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
                                ::std::vec![#(::pactum::__serde_json::to_value(#napi_json_args).unwrap_or(::pactum::__serde_json::Value::Null)),*],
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
            #m_ident: crate::bind_js_method(__pactum_env, &__obj, #m_camel, #m_snake)?,
        });
        napi_methods.push(quote! {
            #async_kw fn #m_ident(#(#orig_params),*) #napi_ret {
                #napi_call
            }
        });
    }

    let rust_async_attr = if has_method_async {
        quote! {
            #[cfg_attr(not(target_arch = "wasm32"), ::pactum::__async_trait::async_trait)]
            #[cfg_attr(target_arch = "wasm32", ::pactum::__async_trait::async_trait(?Send))]
        }
    } else {
        TokenStream::new()
    };

    let uniffi_export_mod = format_ident!("__pactum_uniffi_export_{snake}");
    let uniffi_mod = format_ident!("__pactum_uniffi_trait_{snake}");
    let adapter_ident = format_ident!("{trait_unraw}Adapter");
    let uniffi_alias = format_ident!("{trait_unraw}_pactum_uniffi");
    let from_uniffi_fn = format_ident!("{trait_unraw}_pactum_from_uniffi");

    let napi_mod = format_ident!("__pactum_napi_trait_{snake}");
    let napi_struct = format_ident!("{trait_unraw}Napi");
    let from_napi_fn = format_ident!("{trait_unraw}_pactum_from_napi");

    let napi_tokens = if !cfg!(feature = "json") {
        TokenStream::new()
    } else if all_async {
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
                #[allow(non_snake_case)]
                pub fn #from_napi_fn(
                    __pactum_env: &::napi::Env,
                    __pactum_val: ::napi::bindgen_prelude::Unknown<'_>,
                ) -> ::napi::Result<::std::sync::Arc<dyn super::#trait_ident>> {
                    use ::napi::bindgen_prelude::{FromNapiValue, Object, ValueType};
                    use ::napi::JsValue as _;
                    if !matches!(__pactum_val.get_type()?, ValueType::Object) || __pactum_val.is_array()? {
                        return ::core::result::Result::Err(::napi::Error::from_reason(
                            "expected JS resolver object",
                        ));
                    }
                    let __obj: Object<'_> =
                        unsafe { FromNapiValue::from_napi_value(__pactum_env.raw(), __pactum_val.raw())? };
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
                #rust_async_attr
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
