use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, Ident, Path, Result, Type};

use super::parse::is_option;
use super::{
    cfg_attr_for_feature, companion_path, AsyncConstraintKind, Check, Constraint, FieldInfo,
    PactumContainerOpts, ResolvedScope,
};

fn async_checks_for_scope<'a>(checks: &'a [Check], scope_name: Option<&str>) -> Vec<&'a Check> {
    let mut out = Vec::new();
    for c in checks {
        match c {
            Check::Scoped {
                scope,
                checks: inner,
            } => {
                if scope_name == Some(scope.as_str()) {
                    for ic in inner {
                        if matches!(
                            ic,
                            Check::Resolve { .. }
                                | Check::AsyncWith { .. }
                                | Check::AsyncRule { .. }
                        ) {
                            out.push(ic);
                        }
                    }
                }
            }
            Check::Resolve { .. } | Check::AsyncWith { .. } | Check::AsyncRule { .. }
                if scope_name.is_none() =>
            {
                out.push(c);
            }
            _ => {}
        }
    }
    out
}

fn has_async_nested_check(checks: &[Check]) -> bool {
    checks.iter().any(|c| matches!(c, Check::AsyncNested))
}

pub(crate) fn validate_resolver_requirements(
    model_name: &Ident,
    opts: &PactumContainerOpts,
    scopes: &[ResolvedScope],
    fields_groups: &[&[FieldInfo]],
    constraints_groups: &[&[Constraint]],
) -> Result<()> {
    let has_direct_for = |target: Option<&str>| -> bool {
        let field_hit = fields_groups.iter().any(|fields| {
            fields
                .iter()
                .any(|f| !async_checks_for_scope(&f.checks, target).is_empty())
        });
        let constraint_hit = constraints_groups.iter().any(|cs| {
            cs.iter()
                .any(|c| c.async_kind.is_some() && c.scope.as_deref() == target)
        });
        field_hit || constraint_hit
    };

    if has_direct_for(None) && opts.unscoped_resolver.is_none() {
        return Err(Error::new(
            model_name.span(),
            "async checks require #[pactum(resolver = MyResolver)] on the struct or enum",
        ));
    }

    for sc in scopes {
        if has_direct_for(Some(&sc.name)) && sc.resolver.is_none() {
            return Err(Error::new(
                model_name.span(),
                format!(
                    "async checks in scope `{}` require #[pactum(scope({}, resolver = MyResolver))] on the struct or enum",
                    sc.name, sc.name
                ),
            ));
        }
    }
    Ok(())
}

pub(crate) struct EnumVariantAsyncInput<'a> {
    pub vname: &'a Ident,
    pub is_unit: bool,
    pub is_named: bool,
    pub fields: &'a [FieldInfo],
    pub field_idents: &'a [Ident],
    pub constraints: &'a [Constraint],
}

fn is_copy_scalar(ty: &Type) -> bool {
    let inner = unwrap_option_type(ty);
    matches!(
        inner,
        Type::Path(p) if p.path.segments.last().is_some_and(|s| matches!(
            s.ident.to_string().as_str(),
            "bool" | "char" | "i8" | "i16" | "i32" | "i64" | "i128" | "isize"
                | "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "f32" | "f64"
        ))
    )
}

fn unwrap_option_type(ty: &Type) -> &Type {
    if let Type::Path(p) = ty {
        if let Some(last) = p.path.segments.last() {
            if last.ident == "Option" {
                if let syn::PathArguments::AngleBracketed(args) = &last.arguments {
                    if let Some(syn::GenericArgument::Type(inner)) = args.args.first() {
                        return inner;
                    }
                }
            }
        }
    }
    ty
}

fn build_async_generics(
    generics: &syn::Generics,
    resolver_bounds: Option<&[syn::TypeParamBound]>,
    nested_field_types: &[Type],
    child_scope_ty: &TokenStream,
    krate: &Path,
) -> syn::Generics {
    let mut async_generics = generics.clone();
    let r_param: syn::GenericParam = if let Some(bounds) = resolver_bounds {
        syn::parse_quote!(__PactumR: #(#bounds)+* + ?::core::marker::Sized + ::core::marker::Sync)
    } else {
        syn::parse_quote!(__PactumR: ?::core::marker::Sized + ::core::marker::Sync)
    };
    async_generics.params.push(r_param);
    if !generics.params.is_empty() || !nested_field_types.is_empty() {
        let wc = async_generics.make_where_clause();
        if !generics.params.is_empty() {
            wc.predicates
                .push(syn::parse_quote!(Self: ::core::marker::Sync));
        }
        for ty in nested_field_types {
            wc.predicates.push(syn::parse_quote!(
                #ty: #krate::AsyncValidate<__PactumR, #child_scope_ty> + ::core::marker::Sync
            ));
        }
    }
    async_generics
}

#[allow(clippy::too_many_lines)]
fn field_async_stmts(
    field: &FieldInfo,
    access: &TokenStream,
    already_ref: bool,
    scope_name: Option<&str>,
    child_scope_ty: &TokenStream,
    krate: &Path,
) -> TokenStream {
    if field.skipped {
        return TokenStream::new();
    }
    let wire_name = field.issue_name();
    let is_opt = is_option(&field.ty);
    let scalar = is_copy_scalar(&field.ty);
    let mut stmts = Vec::new();

    for check in async_checks_for_scope(&field.checks, scope_name) {
        let (always, call_fn_body) = match check {
            Check::Resolve {
                method,
                code,
                reason,
                always,
            } => {
                let arg_expr = if is_opt {
                    if scalar {
                        quote! { *__v }
                    } else {
                        quote! { __v }
                    }
                } else if already_ref {
                    if scalar {
                        quote! { *#access }
                    } else {
                        quote! { #access }
                    }
                } else if scalar {
                    quote! { #access }
                } else {
                    quote! { &#access }
                };
                (
                    *always,
                    quote! {
                        let __out = __pactum_resolver.#method(#arg_expr).await;
                        match #krate::AsyncCheckOutcome::into_async_result(__out, #wire_name, #code, #reason) {
                            #krate::AsyncCheckResult::Issues(__errs) => __issues.extend(__errs),
                            #krate::AsyncCheckResult::Host(__herr) => {
                                return ::core::result::Result::Err(#krate::AsyncValidationError::Host(__herr));
                            }
                        }
                    },
                )
            }
            Check::AsyncWith {
                func,
                code,
                reason,
                always,
            } => {
                let arg_expr = if is_opt {
                    quote! { __v }
                } else if already_ref {
                    quote! { #access }
                } else {
                    quote! { &#access }
                };
                (
                    *always,
                    quote! {
                        let __out = (#func)(#arg_expr, __pactum_resolver).await;
                        match #krate::AsyncCheckOutcome::into_async_result(__out, #wire_name, #code, #reason) {
                            #krate::AsyncCheckResult::Issues(__errs) => __issues.extend(__errs),
                            #krate::AsyncCheckResult::Host(__herr) => {
                                return ::core::result::Result::Err(#krate::AsyncValidationError::Host(__herr));
                            }
                        }
                    },
                )
            }
            Check::AsyncRule { path, always } => {
                let async_fn = companion_path(path, "pactum_async_check");
                let arg_expr = if is_opt {
                    quote! { __v }
                } else if already_ref {
                    quote! { #access }
                } else {
                    quote! { &#access }
                };
                (
                    *always,
                    quote! {
                        match #async_fn(#wire_name, #arg_expr, __pactum_ctx, __pactum_resolver).await {
                            ::core::result::Result::Ok(()) => {}
                            ::core::result::Result::Err(#krate::AsyncValidationError::Host(__herr)) => {
                                return ::core::result::Result::Err(#krate::AsyncValidationError::Host(__herr));
                            }
                            ::core::result::Result::Err(#krate::AsyncValidationError::Issues(__errs)) => {
                                __issues.extend(__errs);
                            }
                        }
                    },
                )
            }
            _ => continue,
        };

        let guarded = if always {
            call_fn_body
        } else {
            quote! {
                if !__issues[..__sync_issue_len].iter().any(|__i| __i.field == #wire_name) {
                    #call_fn_body
                }
            }
        };

        if is_opt {
            let opt_src = if already_ref {
                quote! { *#access }
            } else {
                quote! { #access }
            };
            stmts.push(quote! {
                if let ::core::option::Option::Some(ref __v) = #opt_src {
                    #guarded
                }
            });
        } else {
            stmts.push(guarded);
        }
    }

    if has_async_nested_check(&field.checks) {
        let nested_ref = if already_ref {
            quote! { #access }
        } else {
            quote! { &#access }
        };
        stmts.push(quote! {
            match #krate::AsyncValidate::<__PactumR, #child_scope_ty>::validate_async_with(#nested_ref, __pactum_ctx, __pactum_resolver).await {
                ::core::result::Result::Ok(()) => {}
                ::core::result::Result::Err(#krate::AsyncValidationError::Host(__herr)) => {
                    return ::core::result::Result::Err(#krate::AsyncValidationError::Host(__herr));
                }
                ::core::result::Result::Err(#krate::AsyncValidationError::Issues(__inner)) => {
                    for __pi in #krate::prefix_nested(#wire_name, __inner) {
                        if !__issues[..__sync_issue_len].contains(&__pi) {
                            __issues.push(__pi);
                        }
                    }
                }
            }
        });
    }

    quote! { #(#stmts)* }
}

fn async_constraint_stmts(
    constraints: &[Constraint],
    scope_name: Option<&str>,
    krate: &Path,
) -> TokenStream {
    let mut stmts = Vec::new();
    for c in constraints {
        let Some(kind) = &c.async_kind else { continue };
        if c.scope.as_deref() != scope_name {
            continue;
        }
        let code = &c.code;
        let field = &c.field;
        let reason = &c.reason;
        let call = match kind {
            AsyncConstraintKind::With(fn_expr) => {
                quote! { (#fn_expr)(self, __pactum_resolver).await }
            }
            AsyncConstraintKind::Resolve(method) => quote! { __pactum_resolver.#method(self).await },
        };
        let body = quote! {
            let __out = #call;
            match #krate::AsyncCheckOutcome::into_async_result(__out, #field, #code, #reason) {
                #krate::AsyncCheckResult::Issues(__errs) => __issues.extend(__errs),
                #krate::AsyncCheckResult::Host(__herr) => {
                    return ::core::result::Result::Err(#krate::AsyncValidationError::Host(__herr));
                }
            }
        };
        if c.always {
            stmts.push(body);
        } else if c.explicit_field {
            stmts.push(quote! {
                if !__issues[..__sync_issue_len].iter().any(|__i| __i.field == #field) {
                    #body
                }
            });
        } else {
            stmts.push(quote! {
                if __sync_issue_len == 0 {
                    #body
                }
            });
        }
    }
    quote! { #(#stmts)* }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn struct_async_impl(
    name: &Ident,
    generics: &syn::Generics,
    fields: &[FieldInfo],
    constraints: &[Constraint],
    scope_name: Option<&str>,
    scope_ty: &TokenStream,
    child_scope_ty: &TokenStream,
    resolver_bounds: Option<&[syn::TypeParamBound]>,
    feature: Option<&str>,
    krate: &Path,
) -> TokenStream {
    let cfg = cfg_attr_for_feature(feature);
    let (_, ty_generics, _) = generics.split_for_impl();
    let sync_call = if scope_name.is_some() {
        quote! { <Self as #krate::ScopedValidate<#scope_ty>>::validate_scoped_with(self, __pactum_ctx) }
    } else {
        quote! { <Self as #krate::Validate>::validate_with(self, __pactum_ctx) }
    };

    let has_direct_async = fields
        .iter()
        .filter(|f| !f.skipped)
        .any(|f| !async_checks_for_scope(&f.checks, scope_name).is_empty())
        || constraints
            .iter()
            .any(|c| c.async_kind.is_some() && c.scope.as_deref() == scope_name);
    let nested_field_types: Vec<Type> = fields
        .iter()
        .filter(|f| !f.skipped && has_async_nested_check(&f.checks))
        .map(|f| f.ty.clone())
        .collect();

    if !has_direct_async && nested_field_types.is_empty() {
        let async_generics = build_async_generics(generics, None, &[], child_scope_ty, krate);
        let (async_impl_generics, _, async_where) = async_generics.split_for_impl();
        return quote! {
            #cfg
            #[cfg_attr(not(target_arch = "wasm32"), #krate::__async_trait::async_trait)]
            #[cfg_attr(target_arch = "wasm32", #krate::__async_trait::async_trait(?Send))]
            impl #async_impl_generics #krate::AsyncValidate<__PactumR, #scope_ty> for #name #ty_generics #async_where {
                async fn validate_async_with(
                    &self,
                    __pactum_ctx: &#krate::ValidationContext,
                    _resolver: &__PactumR,
                ) -> ::core::result::Result<(), #krate::AsyncValidationError> {
                    #sync_call.map_err(#krate::AsyncValidationError::Issues)
                }
            }
        };
    }

    let async_generics = build_async_generics(
        generics,
        resolver_bounds,
        &nested_field_types,
        child_scope_ty,
        krate,
    );
    let (async_impl_generics, _, async_where) = async_generics.split_for_impl();
    let field_stmts: Vec<_> = fields
        .iter()
        .filter_map(|f| {
            let access = f.member_access()?;
            Some(field_async_stmts(
                f,
                &access,
                false,
                scope_name,
                child_scope_ty,
                krate,
            ))
        })
        .collect();
    let c_stmts = async_constraint_stmts(constraints, scope_name, krate);

    quote! {
        #cfg
        #[cfg_attr(not(target_arch = "wasm32"), #krate::__async_trait::async_trait)]
        #[cfg_attr(target_arch = "wasm32", #krate::__async_trait::async_trait(?Send))]
        impl #async_impl_generics #krate::AsyncValidate<__PactumR, #scope_ty> for #name #ty_generics #async_where {
            async fn validate_async_with(
                &self,
                __pactum_ctx: &#krate::ValidationContext,
                __pactum_resolver: &__PactumR,
            ) -> ::core::result::Result<(), #krate::AsyncValidationError> {
                let mut __issues: ::std::vec::Vec<#krate::FieldIssue> = match #sync_call {
                    ::core::result::Result::Ok(()) => ::std::vec::Vec::new(),
                    ::core::result::Result::Err(__es) => __es,
                };
                let __sync_issue_len = __issues.len();
                #(#field_stmts)*
                #c_stmts
                if __issues.is_empty() {
                    ::core::result::Result::Ok(())
                } else {
                    ::core::result::Result::Err(#krate::AsyncValidationError::Issues(__issues))
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(crate) fn enum_async_impl(
    name: &Ident,
    generics: &syn::Generics,
    variants: &[EnumVariantAsyncInput<'_>],
    constraints: &[Constraint],
    scope_name: Option<&str>,
    scope_ty: &TokenStream,
    child_scope_ty: &TokenStream,
    resolver_bounds: Option<&[syn::TypeParamBound]>,
    feature: Option<&str>,
    krate: &Path,
) -> TokenStream {
    let cfg = cfg_attr_for_feature(feature);
    let (_, ty_generics, _) = generics.split_for_impl();
    let sync_call = if scope_name.is_some() {
        quote! { <Self as #krate::ScopedValidate<#scope_ty>>::validate_scoped_with(self, __pactum_ctx) }
    } else {
        quote! { <Self as #krate::Validate>::validate_with(self, __pactum_ctx) }
    };

    let has_direct_async = variants.iter().any(|v| {
        v.fields
            .iter()
            .filter(|f| !f.skipped)
            .any(|f| !async_checks_for_scope(&f.checks, scope_name).is_empty())
            || v.constraints
                .iter()
                .any(|c| c.async_kind.is_some() && c.scope.as_deref() == scope_name)
    }) || constraints
        .iter()
        .any(|c| c.async_kind.is_some() && c.scope.as_deref() == scope_name);

    let mut nested_field_types: Vec<Type> = Vec::new();
    for v in variants {
        for f in v.fields {
            if !f.skipped && has_async_nested_check(&f.checks) {
                nested_field_types.push(f.ty.clone());
            }
        }
    }

    if !has_direct_async && nested_field_types.is_empty() {
        let async_generics = build_async_generics(generics, None, &[], child_scope_ty, krate);
        let (async_impl_generics, _, async_where) = async_generics.split_for_impl();
        return quote! {
            #cfg
            #[cfg_attr(not(target_arch = "wasm32"), #krate::__async_trait::async_trait)]
            #[cfg_attr(target_arch = "wasm32", #krate::__async_trait::async_trait(?Send))]
            impl #async_impl_generics #krate::AsyncValidate<__PactumR, #scope_ty> for #name #ty_generics #async_where {
                async fn validate_async_with(
                    &self,
                    __pactum_ctx: &#krate::ValidationContext,
                    _resolver: &__PactumR,
                ) -> ::core::result::Result<(), #krate::AsyncValidationError> {
                    #sync_call.map_err(#krate::AsyncValidationError::Issues)
                }
            }
        };
    }

    let async_generics = build_async_generics(
        generics,
        resolver_bounds,
        &nested_field_types,
        child_scope_ty,
        krate,
    );
    let (async_impl_generics, _, async_where) = async_generics.split_for_impl();

    let mut arms = Vec::new();
    for v in variants {
        let vname = v.vname;
        let idents = v.field_idents;
        let f_stmts: Vec<_> = v
            .fields
            .iter()
            .zip(idents.iter())
            .map(|(f, ident)| {
                field_async_stmts(
                    f,
                    &quote! { #ident },
                    true,
                    scope_name,
                    child_scope_ty,
                    krate,
                )
            })
            .collect();
        let vc_stmts = async_constraint_stmts(v.constraints, scope_name, krate);
        if v.is_unit {
            arms.push(quote! {
                Self::#vname => { #vc_stmts }
            });
        } else if v.is_named {
            arms.push(quote! {
                Self::#vname { #(ref #idents),* } => {
                    #(#f_stmts)*
                    #vc_stmts
                }
            });
        } else {
            arms.push(quote! {
                Self::#vname(#(ref #idents),*) => {
                    #(#f_stmts)*
                    #vc_stmts
                }
            });
        }
    }

    let match_arms = if variants.is_empty() {
        quote! { match *self {} }
    } else {
        quote! {
            match self {
                #(#arms),*
            }
        }
    };

    let c_stmts = async_constraint_stmts(constraints, scope_name, krate);
    quote! {
        #cfg
        #[cfg_attr(not(target_arch = "wasm32"), #krate::__async_trait::async_trait)]
        #[cfg_attr(target_arch = "wasm32", #krate::__async_trait::async_trait(?Send))]
        impl #async_impl_generics #krate::AsyncValidate<__PactumR, #scope_ty> for #name #ty_generics #async_where {
            async fn validate_async_with(
                &self,
                __pactum_ctx: &#krate::ValidationContext,
                __pactum_resolver: &__PactumR,
            ) -> ::core::result::Result<(), #krate::AsyncValidationError> {
                let mut __issues: ::std::vec::Vec<#krate::FieldIssue> = match #sync_call {
                    ::core::result::Result::Ok(()) => ::std::vec::Vec::new(),
                    ::core::result::Result::Err(__es) => __es,
                };
                let __sync_issue_len = __issues.len();
                #match_arms
                #c_stmts
                if __issues.is_empty() {
                    ::core::result::Result::Ok(())
                } else {
                    ::core::result::Result::Err(#krate::AsyncValidationError::Issues(__issues))
                }
            }
        }
    }
}
