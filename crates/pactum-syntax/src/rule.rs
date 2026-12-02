use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{braced, bracketed, FnArg, Ident, ItemFn, Meta, Path, Result, Token, Type, Visibility};

use crate::model::{
    check_tokens, invariant_vec_expr, normalizer_vec_expr, normalize_value, parse_metas,
    parse_one_check, parse_one_norm, Check, Norm,
};

#[allow(clippy::too_many_lines)]
pub fn expand_pactum_rule(
    attr: &TokenStream,
    input: &ItemFn,
    default_crate: &str,
) -> Result<TokenStream> {
    let mut code = "CUSTOM_RULE".to_string();
    let mut krate: Path = syn::parse_str(default_crate)?;
    if !attr.is_empty() {
        let metas = parse_metas(attr.clone())?;
        for meta in metas {
            match meta {
                Meta::NameValue(nv) if nv.path.is_ident("code") => {
                    let syn::Expr::Lit(syn::ExprLit {
                        lit: syn::Lit::Str(s),
                        ..
                    }) = nv.value
                    else {
                        return Err(syn::Error::new_spanned(
                            nv.value,
                            "expected string literal for `code = \"...\"`",
                        ));
                    };
                    code = s.value();
                }
                Meta::NameValue(nv) if nv.path.is_ident("crate") => match nv.value {
                    syn::Expr::Lit(syn::ExprLit {
                        lit: syn::Lit::Str(s),
                        ..
                    }) => {
                        krate = s.parse::<Path>()?;
                    }
                    syn::Expr::Path(p) => {
                        krate = p.path;
                    }
                    other => {
                        return Err(syn::Error::new_spanned(
                            other,
                            "expected crate path for `crate = ...`",
                        ));
                    }
                },
                other => {
                    return Err(syn::Error::new_spanned(
                        other,
                        "#[pactum_rule(...)] only supports `code = \"...\"` and `crate = ...`",
                    ));
                }
            }
        }
    }

    let vis = &input.vis;
    let name = &input.sig.ident;
    let spec_name = format_ident!("{name}_rule_spec");
    let norm_fn = format_ident!("{name}_pactum_norm");
    let check_fn = format_ident!("{name}_pactum_check");
    let async_check_fn = format_ident!("{name}_pactum_async_check");
    let inv_fn = format_ident!("{name}_pactum_invariants");
    let normalizers_fn = format_ident!("{name}_pactum_normalizers");
    let detail = format!("custom rule {name}");
    let generics = &input.sig.generics;
    let (impl_generics, _, where_clause) = generics.split_for_impl();

    if input.sig.asyncness.is_some() {
        let (target_ty, is_mut_ref) = extract_param_type(input)?;
        if is_mut_ref {
            return Err(syn::Error::new_spanned(
                &input.sig,
                "async #[pactum_rule] must take (&T, &R) rather than &mut T",
            ));
        }
        let resolver_ty = extract_second_ref_type(input)?;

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
                ::std::vec![#krate::InvariantSpec {
                    code: #code.to_string(),
                    field: ::core::option::Option::Some(field.to_string()),
                    kind: "async_rule".to_string(),
                    detail: #detail.to_string(),
                    scope: ::core::option::Option::None,
                }]
            }
        });
    }

    let (target_ty, is_mut_ref) = extract_param_type(input)?;
    let norm_body = if is_mut_ref {
        quote! { let _ = #name(val); }
    } else {
        quote! {}
    };
    let check_body = if is_mut_ref {
        quote! {
            let mut __tmp = ::std::borrow::ToOwned::to_owned(val);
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

        #vis fn #norm_fn #impl_generics (val: &mut #target_ty) #where_clause {
            #norm_body
        }

        #[allow(clippy::ptr_arg)]
        #vis fn #check_fn #impl_generics (
            field: &str,
            val: &#target_ty,
            _ctx: &#krate::ValidationContext,
        ) -> ::core::result::Result<(), ::std::vec::Vec<#krate::FieldIssue>> #where_clause {
            #check_body
        }

        #vis fn #inv_fn(field: &str) -> ::std::vec::Vec<#krate::InvariantSpec> {
            ::std::vec![#krate::InvariantSpec {
                code: #code.to_string(),
                field: ::core::option::Option::Some(field.to_string()),
                kind: "rule".to_string(),
                detail: #detail.to_string(),
                scope: ::core::option::Option::None,
            }]
        }

        #vis fn #normalizers_fn() -> ::std::vec::Vec<::std::string::String> {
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
        let mut elem = (*ref_ty.elem).clone();
        strip_ref_lifetimes(&mut elem);
        if let Type::Path(p) = &elem {
            if p.path.is_ident("str") {
                return Ok((syn::parse_quote!(::std::string::String), is_mut));
            }
        }
        return Ok((elem, is_mut));
    }
    Err(syn::Error::new_spanned(
        &pat_ty.ty,
        "#[pactum_rule] first parameter must be a reference (&T or &mut T)",
    ))
}

fn strip_ref_lifetimes(ty: &mut Type) {
    if let Type::Reference(r) = ty {
        r.lifetime = None;
        strip_ref_lifetimes(&mut r.elem);
    }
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
    fn parse(input: ParseStream<'_>) -> Result<Self> {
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
                        norms.push(Norm::Rule(path.clone()));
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

        let type_alias = format_ident!("__PactumRuleTy_{name}");
        let norm_fn = format_ident!("{name}_pactum_norm");
        let check_fn = format_ident!("{name}_pactum_check");
        let inv_fn = format_ident!("{name}_pactum_invariants");
        let normalizers_fn = format_ident!("{name}_pactum_normalizers");

        // Avoid running `Norm::Rule` normalizers twice when `rule(base)` is in both `norms` & `checks`:
        let checks_without_dup_rule_norms: Vec<Check> = rule
            .checks
            .iter()
            .filter(|c| {
                !matches!(c, Check::Rule(p) if rule.norms.iter().any(|n| matches!(n, Norm::Rule(np) if np == p)))
            })
            .cloned()
            .collect();

        let norm_body = normalize_value(
            &quote! { val },
            false,
            &rule.norms,
            &checks_without_dup_rule_norms,
            true,
            &krate,
        );

        let mut check_stmts = Vec::new();
        let field_tok = quote! { field };
        let val_tok = quote! { val };
        let issues_tok = quote! { __issues };
        for c in &rule.checks {
            check_stmts.push(check_tokens(
                c,
                &field_tok,
                &val_tok,
                None,
                &issues_tok,
                &krate,
            )?);
        }

        let norms_expr =
            normalizer_vec_expr(&rule.norms, &checks_without_dup_rule_norms, &krate);
        let inv_expr = invariant_vec_expr(quote! { field }, &rule.checks, &krate);

        out.extend(quote! {
            #[doc(hidden)]
            #[allow(non_camel_case_types)]
            #vis type #type_alias = #ty;

            #vis fn #norm_fn(val: &mut #type_alias) {
                #norm_body
            }

            #[allow(clippy::ptr_arg)]
            #vis fn #check_fn(
                field: &str,
                val: &#type_alias,
                __pactum_ctx: &#krate::ValidationContext,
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

            #vis fn #normalizers_fn() -> ::std::vec::Vec<::std::string::String> {
                #norms_expr
            }

            #vis mod #name {
                pub fn normalize(val: &mut super::#type_alias) {
                    super::#norm_fn(val);
                }

                #[allow(clippy::ptr_arg)]
                pub fn validate(
                    field: &str,
                    val: &super::#type_alias,
                    ctx: &#krate::ValidationContext,
                ) -> ::core::result::Result<(), ::std::vec::Vec<#krate::FieldIssue>> {
                    super::#check_fn(field, val, ctx)
                }

                pub fn parse(mut val: super::#type_alias) -> ::core::result::Result<super::#type_alias, ::std::vec::Vec<#krate::FieldIssue>> {
                    normalize(&mut val);
                    validate(#name_str, &val, &#krate::ValidationContext::default())?;
                    ::core::result::Result::Ok(val)
                }

                pub fn invariants(field: &str) -> ::std::vec::Vec<#krate::InvariantSpec> {
                    super::#inv_fn(field)
                }

                pub fn normalizers() -> ::std::vec::Vec<::std::string::String> {
                    super::#normalizers_fn()
                }
            }
        });
    }

    Ok(out)
}
