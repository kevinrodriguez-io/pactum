use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, Expr, Ident, Path, Result};

use super::parse::{is_async_check, is_option};
use super::{companion_path, Check, Constraint, FieldInfo, PhoneLocale};

pub(crate) fn validate_fields_for_scope(
    fields: &[FieldInfo],
    constraints: &[Constraint],
    scope: Option<(&str, &TokenStream)>,
    krate: &Path,
) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for field in fields {
        let Some(access) = field.member_access() else {
            continue;
        };
        stmts.push(validate_value_for_scope(
            access,
            field.issue_name(),
            is_option(&field.ty),
            &field.checks,
            Some(quote! { self }),
            false,
            scope,
            krate,
        )?);
    }
    let constraint_checks = constraint_tokens(constraints, scope.map(|(s, _)| s), krate)?;
    Ok(quote! {
        #(#stmts)*
        #constraint_checks
    })
}

pub(crate) fn validate_binding_fields_for_scope(
    fields: &[FieldInfo],
    idents: &[Ident],
    scope: Option<(&str, &TokenStream)>,
    krate: &Path,
) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for (field, ident) in fields.iter().zip(idents) {
        stmts.push(validate_value_for_scope(
            quote! { #ident },
            field.issue_name(),
            is_option(&field.ty),
            &field.checks,
            None,
            true,
            scope,
            krate,
        )?);
    }
    Ok(quote! { #(#stmts)* })
}

fn sync_checks_for_scope<'a>(checks: &'a [Check], scope_name: Option<&str>) -> Vec<&'a Check> {
    let mut out = Vec::new();
    for c in checks {
        match c {
            Check::Scoped {
                scope,
                checks: inner,
            } => {
                if scope_name == Some(scope.as_str()) {
                    for ic in inner {
                        if !is_async_check(ic) {
                            out.push(ic);
                        }
                    }
                }
            }
            other if !is_async_check(other) => out.push(other),
            _ => {}
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn validate_value_for_scope(
    owned_access: TokenStream,
    field_name: &str,
    is_opt: bool,
    checks: &[Check],
    self_access: Option<TokenStream>,
    already_ref: bool,
    scope: Option<(&str, &TokenStream)>,
    krate: &Path,
) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    let place = if already_ref {
        quote! { #owned_access }
    } else {
        quote! { &(#owned_access) }
    };
    let filtered = sync_checks_for_scope(checks, scope.map(|(s, _)| s));
    let scope_ty = scope.map(|(_, ty)| ty);
    for check in filtered {
        if is_opt && !matches!(check, Check::Nested) {
            let inner = quote! { __v };
            let check_stmt = check_tokens_with_scope(
                check,
                quote! { #field_name },
                &inner,
                self_access.as_ref(),
                quote! { __issues },
                scope_ty,
                krate,
            )?;
            if already_ref {
                stmts.push(quote! {
                    if let Some(ref __v) = *#owned_access {
                        #check_stmt
                    }
                });
            } else {
                stmts.push(quote! {
                    if let Some(ref __v) = #owned_access {
                        #check_stmt
                    }
                });
            }
        } else if is_opt && matches!(check, Check::Nested) {
            let check_stmt = check_tokens_with_scope(
                check,
                quote! { #field_name },
                &quote! { #owned_access },
                self_access.as_ref(),
                quote! { __issues },
                scope_ty,
                krate,
            )?;
            stmts.push(check_stmt);
        } else {
            let check_stmt = check_tokens_with_scope(
                check,
                quote! { #field_name },
                &place,
                self_access.as_ref(),
                quote! { __issues },
                scope_ty,
                krate,
            )?;
            stmts.push(check_stmt);
        }
    }
    Ok(quote! { #(#stmts)* })
}

pub(crate) fn check_tokens(
    check: &Check,
    field_expr: TokenStream,
    access: &TokenStream,
    self_access: Option<&TokenStream>,
    sink: TokenStream,
    krate: &Path,
) -> Result<TokenStream> {
    check_tokens_with_scope(check, field_expr, access, self_access, sink, None, krate)
}

fn check_tokens_with_scope(
    check: &Check,
    field_expr: TokenStream,
    access: &TokenStream,
    self_access: Option<&TokenStream>,
    sink: TokenStream,
    scope_ty: Option<&TokenStream>,
    krate: &Path,
) -> Result<TokenStream> {
    let push = quote! {
        if let ::core::result::Result::Err(__e) = __r {
            #sink.push(__e);
        }
    };
    Ok(match check {
        Check::String { min, max, unit } => {
            let min_t = opt_usize(*min);
            let max_t = opt_usize(*max);
            let unit_t = match unit.as_str() {
                "bytes" => quote! { #krate::LengthUnit::Bytes },
                "utf16" => quote! { #krate::LengthUnit::Utf16 },
                _ => quote! { #krate::LengthUnit::Chars },
            };
            quote! {
                let __r = #krate::string_len(#field_expr, #access, #min_t, #max_t, #unit_t);
                #push
            }
        }
        Check::NonEmpty => quote! {
            let __r = #krate::non_empty(#field_expr, #access);
            #push
        },
        Check::Ascii => quote! {
            let __r = #krate::ascii(#field_expr, #access);
            #push
        },
        Check::Alphanumeric => quote! {
            let __r = #krate::alphanumeric(#field_expr, #access);
            #push
        },
        Check::Digits => quote! {
            let __r = #krate::digits(#field_expr, #access);
            #push
        },
        Check::StartsWith(prefix) => quote! {
            let __r = #krate::starts_with(#field_expr, #access, #prefix);
            #push
        },
        Check::EndsWith(suffix) => quote! {
            let __r = #krate::ends_with(#field_expr, #access, #suffix);
            #push
        },
        Check::OneOf(vals) => {
            let lits = vals;
            quote! {
                let __r = #krate::one_of(#field_expr, #access, &[#(#lits),*]);
                #push
            }
        }
        Check::Email => quote! {
            let __r = #krate::check_email(#field_expr, #access);
            #push
        },
        Check::Phone { locale: None } => quote! {
            let __r = #krate::check_phone_e164(#field_expr, #access);
            #push
        },
        Check::Phone {
            locale: Some(PhoneLocale::Static(locale)),
        } => quote! {
            let __r = #krate::check_phone_locale(#field_expr, #access, #locale);
            #push
        },
        Check::Phone {
            locale: Some(PhoneLocale::Field(ident)),
        } => {
            let base = self_access.cloned().ok_or_else(|| {
                Error::new(
                    ident.span(),
                    "phone(locale = self.field) requires a struct receiver",
                )
            })?;
            quote! {
                let __r = #krate::check_phone_locale(#field_expr, #access, &#base.#ident);
                #push
            }
        }
        Check::Uuid => quote! {
            let __r = #krate::check_uuid(#field_expr, #access);
            #push
        },
        Check::Url { require_https } => quote! {
            let __r = #krate::check_url(#field_expr, #access, #require_https);
            #push
        },
        Check::Slug => quote! {
            let __r = #krate::check_slug(#field_expr, #access);
            #push
        },
        Check::Ipv4 => quote! {
            let __r = #krate::check_ipv4(#field_expr, #access);
            #push
        },
        Check::Ipv6 => quote! {
            let __r = #krate::check_ipv6(#field_expr, #access);
            #push
        },
        Check::Ip => quote! {
            let __r = #krate::check_ip(#field_expr, #access);
            #push
        },
        Check::Hostname => quote! {
            let __r = #krate::check_hostname(#field_expr, #access);
            #push
        },
        Check::Semver => quote! {
            let __r = #krate::check_semver(#field_expr, #access);
            #push
        },
        Check::Hex => quote! {
            let __r = #krate::check_hex(#field_expr, #access);
            #push
        },
        Check::Charset(spec) => quote! {
            let __r = #krate::check_charset(#field_expr, #access, #spec);
            #push
        },
        Check::Number {
            min,
            max,
            gt,
            lt,
            multiple_of,
        } => {
            let min_t = opt_f64(*min);
            let max_t = opt_f64(*max);
            let gt_t = opt_f64(*gt);
            let lt_t = opt_f64(*lt);
            let mult = opt_i64(*multiple_of);
            quote! {
                let __r = #krate::NumericValue::check_bounds(*#access, #field_expr, #min_t, #max_t, #gt_t, #lt_t, #mult);
                #push
            }
        }
        Check::Positive => quote! {
            let __r = #krate::NumericValue::check_positive(*#access, #field_expr);
            #push
        },
        Check::NonNegative => quote! {
            let __r = #krate::NumericValue::check_non_negative(*#access, #field_expr);
            #push
        },
        Check::Finite => quote! {
            let __r = #krate::NumericValue::check_finite(*#access, #field_expr);
            #push
        },
        Check::DateYmd => quote! {
            let __r = #krate::check_ymd(#field_expr, #access).map(|_| ());
            #push
        },
        Check::DateRfc3339 => quote! {
            let __r = #krate::check_rfc3339(#field_expr, #access);
            #push
        },
        Check::TimestampMs {
            min,
            max,
            after_now,
            before_now,
        } => {
            let min_t = opt_i64(*min);
            let max_t = opt_i64(*max);
            quote! {
                let __r = #krate::timestamp_ms(
                    #field_expr, *#access, #min_t, #max_t, #after_now, #before_now, ctx,
                );
                #push
            }
        }
        Check::List { min, max, unique } => {
            let min_t = opt_usize(*min);
            let max_t = opt_usize(*max);
            let unique_check = if *unique {
                quote! {
                    let __r = #krate::list_unique(#field_expr, #access);
                    #push
                }
            } else {
                quote! {}
            };
            quote! {
                let __r = #krate::list_len(#field_expr, #access, #min_t, #max_t);
                #push
                #unique_check
            }
        }
        Check::Each { checks, .. } => {
            let mut inner_stmts = Vec::new();
            for c in checks {
                inner_stmts.push(check_tokens(
                    c,
                    quote! { &__elem_field },
                    &quote! { __item },
                    self_access,
                    sink.clone(),
                    krate,
                )?);
            }
            quote! {
                for (__idx, __item) in (#access).iter().enumerate() {
                    let __elem_field = ::std::format!("{}[{__idx}]", #field_expr);
                    #(#inner_stmts)*
                }
            }
        }
        Check::Keys { checks } => {
            let mut inner_stmts = Vec::new();
            for c in checks {
                inner_stmts.push(check_tokens(
                    c,
                    quote! { &__key_field },
                    &quote! { __k },
                    self_access,
                    sink.clone(),
                    krate,
                )?);
            }
            quote! {
                for (__k, _) in (#access).iter() {
                    let __prefix: &str = #field_expr;
                    let __key_field = if __prefix.is_empty() {
                        ::std::format!("{__k}")
                    } else {
                        ::std::format!("{__prefix}.{__k}")
                    };
                    #(#inner_stmts)*
                }
            }
        }
        Check::Values { checks, .. } => {
            let mut inner_stmts = Vec::new();
            for c in checks {
                inner_stmts.push(check_tokens(
                    c,
                    quote! { &__val_field },
                    &quote! { __v_item },
                    self_access,
                    sink.clone(),
                    krate,
                )?);
            }
            quote! {
                for (__k, __v_item) in (#access).iter() {
                    let __prefix: &str = #field_expr;
                    let __val_field = if __prefix.is_empty() {
                        ::std::format!("{__k}")
                    } else {
                        ::std::format!("{__prefix}.{__k}")
                    };
                    #(#inner_stmts)*
                }
            }
        }
        Check::Any(branches) => {
            let mut branch_blocks = Vec::new();
            for branch in branches {
                let check_stmt = check_tokens(
                    branch,
                    quote! { __field_name },
                    access,
                    self_access,
                    quote! { __branch },
                    krate,
                )?;
                branch_blocks.push(quote! {
                    {
                        let mut __branch = ::std::vec::Vec::new();
                        #check_stmt
                        if __branch.is_empty() {
                            __any_ok = true;
                        }
                    }
                });
            }
            quote! {
                {
                    let __field_name = #field_expr;
                    let mut __any_ok = false;
                    #(#branch_blocks)*
                    if !__any_ok {
                        #sink.push(#krate::FieldIssue::new(
                            __field_name,
                            "ANY_FAILED",
                            "did not match any allowed check",
                        ));
                    }
                }
            }
        }
        Check::Not(inner) => {
            let inner_stmt = check_tokens(
                inner,
                quote! { __field_name },
                access,
                self_access,
                quote! { __not_issues },
                krate,
            )?;
            quote! {
                {
                    let __field_name = #field_expr;
                    let mut __not_issues = ::std::vec::Vec::new();
                    #inner_stmt
                    if __not_issues.is_empty() {
                        #sink.push(#krate::FieldIssue::new(
                            __field_name,
                            "NOT_FAILED",
                            "matched a forbidden rule",
                        ));
                    }
                }
            }
        }
        Check::Nested => match scope_ty {
            Some(st) => quote! {
                {
                    if let ::core::result::Result::Err(__inner) =
                        <_ as #krate::ScopedValidate<#st>>::validate_scoped_with(#access, ctx)
                    {
                        #sink.extend(#krate::prefix_nested(#field_expr, __inner));
                    }
                }
            },
            None => quote! {
                {
                    #[allow(unused_imports)]
                    use #krate::Validate as _;
                    if let ::core::result::Result::Err(__inner) = (#access).validate_with(ctx) {
                        #sink.extend(#krate::prefix_nested(#field_expr, __inner));
                    }
                }
            },
        },
        Check::BoolIsTrue => quote! {
            let __r = #krate::bool_is_true(#field_expr, *#access);
            #push
        },
        Check::Rule(path) => {
            let check_fn = companion_path(path, "pactum_check");
            quote! {
                if let ::core::result::Result::Err(__rule_errs) = #check_fn(#field_expr, #access, ctx) {
                    #sink.extend(__rule_errs);
                }
            }
        }
        Check::With { func, code, reason } => quote! {
            {
                let __out = (#func)(#access);
                #sink.extend(#krate::CheckOutcome::into_issues(__out, #field_expr, #code, #reason));
            }
        },
        Check::Scoped { .. }
        | Check::Resolve { .. }
        | Check::AsyncWith { .. }
        | Check::AsyncRule { .. }
        | Check::AsyncNested => {
            return Err(Error::new(
                proc_macro2::Span::call_site(),
                "async or scoped checks are not supported in define_rule!",
            ));
        }
    })
}

fn constraint_matches_scope(c: &Constraint, scope_name: Option<&str>) -> bool {
    match &c.scope {
        None => true,
        Some(s) => scope_name == Some(s.as_str()),
    }
}

pub(crate) fn constraint_tokens(
    constraints: &[Constraint],
    scope_name: Option<&str>,
    krate: &Path,
) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for c in constraints {
        if c.async_kind.is_some() || !constraint_matches_scope(c, scope_name) {
            continue;
        }
        let expr = &c.expr;
        let code = &c.code;
        let field = &c.field;
        let reason = &c.reason;
        stmts.push(quote! {
            if !(#expr) {
                __issues.push(#krate::constraint_issue(#field, #code, #reason));
            }
        });
    }
    Ok(quote! { #(#stmts)* })
}

pub(crate) fn variant_constraint_tokens(
    constraints: &[Constraint],
    scope_name: Option<&str>,
    krate: &Path,
) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for c in constraints {
        if c.async_kind.is_some() || !constraint_matches_scope(c, scope_name) {
            continue;
        }
        let mut expr = c.expr.clone();
        replace_self_fields(&mut expr);
        let code = &c.code;
        let field = &c.field;
        let reason = &c.reason;
        stmts.push(quote! {
            if !(#expr) {
                __issues.push(#krate::constraint_issue(#field, #code, #reason));
            }
        });
    }
    Ok(quote! { #(#stmts)* })
}

fn replace_self_fields(expr: &mut Expr) {
    match expr {
        Expr::Field(f) => {
            let is_self = matches!(&*f.base, Expr::Path(p) if p.path.is_ident("self"));
            if is_self {
                if let syn::Member::Named(ident) = &f.member {
                    let mut segs = syn::punctuated::Punctuated::new();
                    segs.push(syn::PathSegment::from(ident.clone()));
                    *expr = Expr::Path(syn::ExprPath {
                        attrs: Vec::new(),
                        qself: None,
                        path: Path {
                            leading_colon: None,
                            segments: segs,
                        },
                    });
                    return;
                }
            }
            replace_self_fields(&mut f.base);
        }
        Expr::Binary(b) => {
            replace_self_fields(&mut b.left);
            replace_self_fields(&mut b.right);
        }
        Expr::Unary(u) => replace_self_fields(&mut u.expr),
        Expr::Paren(p) => replace_self_fields(&mut p.expr),
        Expr::Group(g) => replace_self_fields(&mut g.expr),
        Expr::Call(c) => {
            replace_self_fields(&mut c.func);
            for arg in &mut c.args {
                replace_self_fields(arg);
            }
        }
        Expr::MethodCall(m) => {
            replace_self_fields(&mut m.receiver);
            for arg in &mut m.args {
                replace_self_fields(arg);
            }
        }
        _ => {}
    }
}

fn opt_usize(value: Option<usize>) -> TokenStream {
    match value {
        Some(v) => quote! { ::core::option::Option::Some(#v) },
        None => quote! { ::core::option::Option::None },
    }
}

fn opt_i64(value: Option<i64>) -> TokenStream {
    match value {
        Some(v) => quote! { ::core::option::Option::Some(#v) },
        None => quote! { ::core::option::Option::None },
    }
}

fn opt_f64(value: Option<f64>) -> TokenStream {
    match value {
        Some(v) => quote! { ::core::option::Option::Some(#v) },
        None => quote! { ::core::option::Option::None },
    }
}
