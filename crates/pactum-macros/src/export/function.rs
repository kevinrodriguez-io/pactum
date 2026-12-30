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

fn is_boltffi_primitive(ty: &Type) -> bool {
    let Type::Path(p) = ty else { return false };
    let Some(ident) = p.path.get_ident() else {
        return false;
    };
    matches!(
        ident.to_string().as_str(),
        "bool"
            | "i8"
            | "u8"
            | "i16"
            | "u16"
            | "i32"
            | "u32"
            | "i64"
            | "u64"
            | "isize"
            | "usize"
            | "f32"
            | "f64"
    )
}

fn lower_ref_param(
    ty: &Type,
    arg_ident: &Ident,
    is_async: bool,
) -> Result<(TokenStream, TokenStream)> {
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
                    if is_async {
                        Ok((quote!(::std::string::String), quote!(&#arg_ident)))
                    } else {
                        Ok((quote!(&str), quote!(#arg_ident)))
                    }
                }
                Type::Slice(slice_ty) => {
                    let elem = &slice_ty.elem;
                    if !is_async && is_boltffi_primitive(elem) {
                        Ok((quote!(&[#elem]), quote!(#arg_ident)))
                    } else {
                        Ok((quote!(::std::vec::Vec<#elem>), quote!(&#arg_ident)))
                    }
                }
                other => Ok((quote!(#other), quote!(&#arg_ident))),
            }
        }
        other => Ok((quote!(#other), quote!(#arg_ident))),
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
    let is_async = item.sig.asyncness.is_some();
    let fn_ident = &item.sig.ident;
    let fn_name_str = fn_ident.unraw().to_string();
    let snake = fn_name_str.to_snake_case();
    let boltffi_mod = format_ident!("__pactum_boltffi_fn_{snake}");

    let mut boltffi_params = Vec::new();
    let mut boltffi_pre_calls = Vec::new();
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
                    let boltffi_trait = companion_path(&trait_path, "pactum_boltffi");
                    let from_boltffi = companion_path(&trait_path, "pactum_from_boltffi");

                    if is_arc {
                        boltffi_params.push(quote! { #arg_ident: impl #boltffi_trait + 'static });
                        boltffi_pre_calls.push(quote! {
                            let #arg_ident: ::std::sync::Arc<dyn #trait_path> =
                                ::std::sync::Arc::new(#from_boltffi(#arg_ident));
                        });
                        call_args.push(quote! { #arg_ident });
                    } else {
                        boltffi_params.push(quote! { #arg_ident: impl #boltffi_trait });
                        boltffi_pre_calls.push(quote! {
                            let #arg_ident = #from_boltffi(#arg_ident);
                        });
                        call_args.push(quote! { &#arg_ident });
                    }
                    continue;
                }

                let (wrapper_ty, call_arg) = lower_ref_param(&pat_ty.ty, arg_ident, is_async)?;
                boltffi_params.push(quote! { #arg_ident: #wrapper_ty });
                call_args.push(call_arg);
            }
        }
    }

    let call_expr = if is_async {
        quote! { super::#fn_ident(#(#call_args),*).await }
    } else {
        quote! { super::#fn_ident(#(#call_args),*) }
    };

    let (boltffi_ret, boltffi_body) = match &item.sig.output {
        ReturnType::Default => (
            quote! { () },
            quote! {
                #(#boltffi_pre_calls)*
                #call_expr;
            },
        ),
        ReturnType::Type(_, ret_ty) => {
            if let Some(ok_ty) = split_pactum_result(ret_ty) {
                let (b_ok, b_map) = if is_unit_type(&ok_ty) {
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
                (
                    quote! { ::core::result::Result<#b_ok, crate::PactumBindError> },
                    quote! {
                        #(#boltffi_pre_calls)*
                        let __res = #call_expr;
                        #b_map
                    },
                )
            } else if is_unit_type(ret_ty) {
                (
                    quote! { () },
                    quote! {
                        #(#boltffi_pre_calls)*
                        #call_expr;
                    },
                )
            } else if is_field_issue(ret_ty) {
                (
                    quote! { crate::PactumIssue },
                    quote! {
                        #(#boltffi_pre_calls)*
                        crate::PactumIssue::from(#call_expr)
                    },
                )
            } else if is_vec_field_issue(ret_ty) {
                (
                    quote! { ::std::vec::Vec<crate::PactumIssue> },
                    quote! {
                        #(#boltffi_pre_calls)*
                        #call_expr
                            .into_iter()
                            .map(crate::PactumIssue::from)
                            .collect()
                    },
                )
            } else {
                (
                    quote! { #ret_ty },
                    quote! {
                        #(#boltffi_pre_calls)*
                        #call_expr
                    },
                )
            }
        }
    };

    let async_kw = if is_async { quote!(async) } else { quote!() };

    Ok(quote! {
        #cfg
        #item

        #cfg
        #[allow(unexpected_cfgs)]
        #[doc(hidden)]
        mod #boltffi_mod {
            #[allow(unused_imports)]
            use super::*;

            #[cfg(feature = "boltffi")]
            #[::boltffi::export]
            pub #async_kw fn #fn_ident(#(#boltffi_params),*) -> #boltffi_ret {
                #boltffi_body
            }
        }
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
        1 => matches!(segs[0].ident.to_string().as_str(), "Error" | "PactumError"),
        _ => {
            segs.first().is_some_and(|first| first.ident == "pactum")
                && segs
                    .last()
                    .is_some_and(|last| matches!(last.ident.to_string().as_str(), "Error" | "PactumError"))
        }
    };
    if is_pactum_err {
        Some(ok_ty.clone())
    } else {
        None
    }
}
