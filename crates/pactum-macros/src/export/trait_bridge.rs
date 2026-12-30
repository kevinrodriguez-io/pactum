use heck::ToSnakeCase;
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
    let mut boltffi_methods = Vec::new();
    let mut adapter_methods = Vec::new();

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
        }
        let m_ident = &method.sig.ident;

        let mut has_receiver = false;
        let mut boltffi_sig_params = Vec::new();
        let mut adapter_args = Vec::new();
        let mut orig_params = Vec::new();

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
                    boltffi_sig_params.push(quote! { &self });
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

                    let (boltffi_ty, to_owned_expr) = match &**ty {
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
                                ),
                                Type::Slice(slice_ty) => {
                                    let elem = &slice_ty.elem;
                                    (
                                        quote!(::std::vec::Vec<#elem>),
                                        quote!(#arg_ident.to_vec()),
                                    )
                                }
                                other => (quote!(#other), quote!(#arg_ident.clone())),
                            }
                        }
                        other => (quote!(#other), quote!(#arg_ident)),
                    };

                    boltffi_sig_params.push(quote! { #arg_ident: #boltffi_ty });
                    adapter_args.push(to_owned_expr);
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

        let (boltffi_ret, adapter_ret, adapter_map) = match &method.sig.output {
            ReturnType::Default => (
                quote! {},
                quote! {},
                quote! { self.0.#m_ident(#(#adapter_args),*)#await_tok },
            ),
            ReturnType::Type(_, ret_ty) => {
                if let Some(ok_ty) = split_pactum_result(ret_ty) {
                    let (b_ok, a_map) = if is_unit_type(&ok_ty) {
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
                        quote! { -> ::core::result::Result<#b_ok, crate::PactumBindError> },
                        quote! { -> #ret_ty },
                        a_map,
                    )
                } else if is_field_issue(ret_ty) {
                    (
                        quote! { -> crate::PactumIssue },
                        quote! { -> #ret_ty },
                        quote! { ::pactum::FieldIssue::from(self.0.#m_ident(#(#adapter_args),*)#await_tok) },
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
                    )
                } else {
                    (
                        quote! { -> #ret_ty },
                        quote! { -> #ret_ty },
                        quote! { self.0.#m_ident(#(#adapter_args),*)#await_tok },
                    )
                }
            }
        };

        boltffi_methods.push(quote! {
            #async_kw fn #m_ident(#(#boltffi_sig_params),*) #boltffi_ret;
        });
        adapter_methods.push(quote! {
            #async_kw fn #m_ident(#(#orig_params),*) #adapter_ret {
                #adapter_map
            }
        });
    }

    let rust_async_attr = if has_method_async {
        quote! {
            #[::pactum::__async_trait::async_trait]
        }
    } else {
        TokenStream::new()
    };

    let boltffi_async_attr = if has_method_async {
        quote! {
            #[::async_trait::async_trait]
            #[allow(improper_ctypes_definitions)]
        }
    } else {
        TokenStream::new()
    };

    let boltffi_export_mod = format_ident!("__pactum_boltffi_export_{snake}");
    let boltffi_mod = format_ident!("__pactum_boltffi_trait_{snake}");
    let adapter_ident = format_ident!("{trait_unraw}Adapter");
    let boltffi_alias = format_ident!("{trait_unraw}_pactum_boltffi");
    let from_boltffi_fn = format_ident!("{trait_unraw}_pactum_from_boltffi");

    Ok(quote! {
        #cfg
        #rust_async_attr
        #item

        #cfg
        #[allow(unexpected_cfgs)]
        #[doc(hidden)]
        #vis mod #boltffi_export_mod {
            #[allow(unused_imports)]
            use super::*;

            #[cfg(feature = "boltffi")]
            #[doc(hidden)]
            pub mod #boltffi_mod {
                use super::*;

                #[::boltffi::export]
                #boltffi_async_attr
                pub trait #trait_ident: ::core::marker::Send + ::core::marker::Sync {
                    #(#boltffi_methods)*
                }

                pub struct #adapter_ident<T>(pub T);

                #rust_async_attr
                impl<T: #trait_ident + ::core::marker::Send + ::core::marker::Sync> super::super::#trait_ident
                    for #adapter_ident<T>
                {
                    #(#adapter_methods)*
                }
            }

            #[cfg(feature = "boltffi")]
            #[doc(hidden)]
            #[allow(non_camel_case_types, unused_imports)]
            pub use #boltffi_mod::#trait_ident as #boltffi_alias;

            #[cfg(feature = "boltffi")]
            #[doc(hidden)]
            #[allow(non_snake_case)]
            pub fn #from_boltffi_fn<T: #boltffi_alias + ::core::marker::Send + ::core::marker::Sync>(
                inner: T,
            ) -> #boltffi_mod::#adapter_ident<T> {
                #boltffi_mod::#adapter_ident(inner)
            }
        }

        #cfg
        #[doc(hidden)]
        #[allow(unused_imports)]
        #vis use #boltffi_export_mod::*;
    })
}
