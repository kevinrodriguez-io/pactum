use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{braced, bracketed, FnArg, Ident, ItemFn, Meta, Path, Result, Token, Type, Visibility};

use crate::model::{
    check_tokens, invariant_vec_expr, normalizer_vec_expr, normalize_value, parse_metas,
    parse_one_check, parse_one_norm, Check, Norm,
};

pub fn expand_pactum_rule(
    attr: TokenStream,
    input: ItemFn,
    default_crate: &str,
) -> Result<TokenStream> {
    let mut code = "CUSTOM_RULE".to_string();
    if !attr.is_empty() {
        if let Ok(Meta::NameValue(nv)) = syn::parse2::<Meta>(attr) {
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

    let krate: Path = syn::parse_str(default_crate)?;
    let vis = &input.vis;
    let name = &input.sig.ident;
    let spec_name = format_ident!("{name}_rule_spec");
    let norm_fn = format_ident!("{name}_pactum_norm");
    let check_fn = format_ident!("{name}_pactum_check");
    let async_check_fn = format_ident!("{name}_pactum_async_check");
    let inv_fn = format_ident!("{name}_pactum_invariants");
    let norms_fn = format_ident!("{name}_pactum_normalizers");
    let detail = format!("custom rule {name}");

    if input.sig.asyncness.is_some() {
        let (target_ty, is_mut_ref) = extract_param_type(&input)?;
        if is_mut_ref {
            return Err(syn::Error::new_spanned(
                &input.sig,
                "async #[pactum_rule] must take (&T, &R) rather than &mut T",
            ));
        }
        let resolver_ty = extract_second_ref_type(&input)?;
        let generics = &input.sig.generics;
        let (_, _, where_clause) = generics.split_for_impl();
        let impl_generics = if generics.params.is_empty() {
            quote! {}
        } else {
            let params = &generics.params;
            quote! { <#params> }
        };

        return Ok(quote! {
            #input

            #vis fn #spec_name() -> #krate::InvariantSpec {
                #krate::InvariantSpec {
                    code: #code.to_string(),
                    field: ::core::option::Option::None,
                    kind: "async_rule".to_string(),
                    detail: #detail.to_string(),
                    scope: ::core::option::Option::None,
                }
            }

            #[allow(clippy::ptr_arg)]
            #vis async fn #async_check_fn #impl_generics (
                field: &str,
                val: &#target_ty,
                _ctx: &#krate::ValidationContext,
                resolver: &#resolver_ty,
            ) -> ::core::result::Result<(), #krate::AsyncValidationError> #where_clause {
                let __res = #name(val, resolver).await;
                match #krate::AsyncCheckOutcome::into_async_result(__res, field, #code, "rule failed") {
                    #krate::AsyncCheckResult::Issues(__errs) => {
                        if __errs.is_empty() {
                            ::core::result::Result::Ok(())
                        } else {
                            ::core::result::Result::Err(#krate::AsyncValidationError::Issues(__errs))
                        }
                    }
                    #krate::AsyncCheckResult::Host(__herr) => {
                        ::core::result::Result::Err(#krate::AsyncValidationError::Host(__herr))
                    }
                }
            }

            #vis fn #inv_fn(field: &str) -> ::std::vec::Vec<#krate::InvariantSpec> {
                vec![#krate::InvariantSpec {
                    code: #code.to_string(),
                    field: ::core::option::Option::Some(field.to_string()),
                    kind: "async_rule".to_string(),
                    detail: #detail.to_string(),
                    scope: ::core::option::Option::None,
                }]
            }
        });
    }

    let (target_ty, is_mut_ref) = extract_param_type(&input)?;
    let norm_body = if is_mut_ref {
        quote! { let _ = #name(val); }
    } else {
        quote! {}
    };
    let check_body = if is_mut_ref {
        quote! {
            let mut __tmp = val.clone();
            let __res = #name(&mut __tmp);
            let __errs = #krate::CheckOutcome::into_issues(__res, field, #code, "rule failed");
            if __errs.is_empty() {
                ::core::result::Result::Ok(())
            } else {
                ::core::result::Result::Err(__errs)
            }
        }
    } else {
        quote! {
            let __res = #name(val);
            let __errs = #krate::CheckOutcome::into_issues(__res, field, #code, "rule failed");
            if __errs.is_empty() {
                ::core::result::Result::Ok(())
            } else {
                ::core::result::Result::Err(__errs)
            }
        }
    };

    Ok(quote! {
        #input

        #vis fn #spec_name() -> #krate::InvariantSpec {
            #krate::InvariantSpec {
                code: #code.to_string(),
                field: ::core::option::Option::None,
                kind: "rule".to_string(),
                detail: #detail.to_string(),
                scope: ::core::option::Option::None,
            }
        }

        #vis fn #norm_fn(val: &mut #target_ty) {
            #norm_body
        }

        #[allow(clippy::ptr_arg)]
        #vis fn #check_fn(
            field: &str,
            val: &#target_ty,
            _ctx: &#krate::ValidationContext,
        ) -> ::core::result::Result<(), ::std::vec::Vec<#krate::FieldIssue>> {
            #check_body
        }

        #vis fn #inv_fn(field: &str) -> ::std::vec::Vec<#krate::InvariantSpec> {
            vec![#krate::InvariantSpec {
                code: #code.to_string(),
                field: ::core::option::Option::Some(field.to_string()),
                kind: "rule".to_string(),
                detail: #detail.to_string(),
                scope: ::core::option::Option::None,
            }]
        }

        #vis fn #norms_fn() -> ::std::vec::Vec<::std::string::String> {
            ::std::vec::Vec::new()
        }
    })
}

fn extract_second_ref_type(input: &ItemFn) -> Result<Type> {
    let Some(FnArg::Typed(pat_ty)) = input.sig.inputs.iter().nth(1) else {
        return Err(syn::Error::new_spanned(
            &input.sig,
            "async #[pactum_rule] function must take (&T, &R)",
        ));
    };
    if let Type::Reference(ref_ty) = &*pat_ty.ty {
        if ref_ty.mutability.is_some() {
            return Err(syn::Error::new_spanned(
                ref_ty,
                "async #[pactum_rule] resolver parameter must be a shared reference &R",
            ));
        }
        return Ok((*ref_ty.elem).clone());
    }
    Err(syn::Error::new_spanned(
        &pat_ty.ty,
        "async #[pactum_rule] second parameter must be a reference &R",
    ))
}

fn extract_param_type(input: &ItemFn) -> Result<(Type, bool)> {
    let Some(FnArg::Typed(pat_ty)) = input.sig.inputs.first() else {
        return Err(syn::Error::new_spanned(
            &input.sig,
            "#[pactum_rule] function must take (&mut T) or (&T)",
        ));
    };
    if let Type::Reference(ref_ty) = &*pat_ty.ty {
        let is_mut = ref_ty.mutability.is_some();
        if let Type::Path(p) = &*ref_ty.elem {
            if p.path.is_ident("str") {
                return Ok((syn::parse_quote!(String), is_mut));
            }
        }
        return Ok(((*ref_ty.elem).clone(), is_mut));
    }
    Ok(((*pat_ty.ty).clone(), false))
}

struct DefineRuleBlock {
    rules: Vec<RuleDef>,
}

struct RuleDef {
    vis: Visibility,
    name: Ident,
    ty: Type,
    norms: Vec<Norm>,
    checks: Vec<Check>,
}

impl Parse for DefineRuleBlock {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut rules = Vec::new();
        while !input.is_empty() {
            let vis: Visibility = input.parse()?;
            let kw: Ident = input.parse()?;
            if kw != "rule" {
                return Err(syn::Error::new(kw.span(), "expected `rule`"));
            }
            let name: Ident = input.parse()?;
            input.parse::<Token![:]>()?;
            let ty: Type = input.parse()?;
            input.parse::<Token![=>]>()?;
            let content;
            if input.peek(syn::token::Bracket) {
                bracketed!(content in input);
            } else {
                braced!(content in input);
            }
            let raw_tokens: TokenStream = content.parse()?;
            let metas = parse_metas(raw_tokens)?;
            let mut norms = Vec::new();
            let mut checks = Vec::new();
            for meta in metas {
                match meta {
                    Meta::List(list) if list.path.is_ident("norm") => {
                        for n in parse_metas(list.tokens)? {
                            norms.push(parse_one_norm(n)?);
                        }
                    }
                    Meta::List(list) if list.path.is_ident("check") => {
                        for c in parse_metas(list.tokens)? {
                            checks.push(parse_one_check(c)?);
                        }
                    }
                    Meta::List(list) if list.path.is_ident("rule") => {
                        let path: Path = syn::parse2(list.tokens)?;
                        checks.push(Check::Rule(path));
                    }
                    other => {
                        checks.push(parse_one_check(other)?);
                    }
                }
            }
            let _ = input.parse::<Option<Token![;]>>()?;
            rules.push(RuleDef {
                vis,
                name,
                ty,
                norms,
                checks,
            });
        }
        Ok(Self { rules })
    }
}

pub fn expand_define_rule(input: TokenStream, default_crate: &str) -> Result<TokenStream> {
    let block: DefineRuleBlock = syn::parse2(input)?;
    let krate: Path = syn::parse_str(default_crate)?;
    let mut out = TokenStream::new();

    for rule in block.rules {
        let vis = &rule.vis;
        let name = &rule.name;
        let ty = &rule.ty;
        let name_str = name.to_string();

        let norm_fn = format_ident!("{name}_pactum_norm");
        let check_fn = format_ident!("{name}_pactum_check");
        let inv_fn = format_ident!("{name}_pactum_invariants");
        let norms_fn = format_ident!("{name}_pactum_normalizers");

        let norm_body = normalize_value(
            quote! { val },
            false,
            &rule.norms,
            &rule.checks,
            true,
            &krate,
        );

        let mut check_stmts = Vec::new();
        for c in &rule.checks {
            check_stmts.push(check_tokens(
                c,
                quote! { field },
                &quote! { val },
                None,
                quote! { __issues },
                &krate,
            )?);
        }

        let norms_expr = normalizer_vec_expr(&rule.norms, &rule.checks, &krate);
        let inv_expr = invariant_vec_expr(quote! { field }, &rule.checks, &krate);

        out.extend(quote! {
            #vis fn #norm_fn(val: &mut #ty) {
                #norm_body
            }

            #[allow(clippy::ptr_arg)]
            #vis fn #check_fn(
                field: &str,
                val: &#ty,
                ctx: &#krate::ValidationContext,
            ) -> ::core::result::Result<(), ::std::vec::Vec<#krate::FieldIssue>> {
                let mut __issues = ::std::vec::Vec::new();
                #(#check_stmts)*
                if __issues.is_empty() {
                    ::core::result::Result::Ok(())
                } else {
                    ::core::result::Result::Err(__issues)
                }
            }

            #vis fn #inv_fn(field: &str) -> ::std::vec::Vec<#krate::InvariantSpec> {
                #inv_expr
            }

            #vis fn #norms_fn() -> ::std::vec::Vec<::std::string::String> {
                #norms_expr
            }

            #vis mod #name {
                #[allow(unused_imports)]
                use super::*;

                pub fn normalize(val: &mut #ty) {
                    #norm_fn(val);
                }

                #[allow(clippy::ptr_arg)]
                pub fn validate(
                    field: &str,
                    val: &#ty,
                    ctx: &#krate::ValidationContext,
                ) -> ::core::result::Result<(), ::std::vec::Vec<#krate::FieldIssue>> {
                    #check_fn(field, val, ctx)
                }

                pub fn parse(mut val: #ty) -> ::core::result::Result<#ty, ::std::vec::Vec<#krate::FieldIssue>> {
                    normalize(&mut val);
                    validate(#name_str, &val, &#krate::ValidationContext::default())?;
                    ::core::result::Result::Ok(val)
                }

                pub fn invariants(field: &str) -> ::std::vec::Vec<#krate::InvariantSpec> {
                    #inv_fn(field)
                }

                pub fn normalizers() -> ::std::vec::Vec<::std::string::String> {
                    #norms_fn()
                }
            }
        });
    }

    Ok(out)
}
