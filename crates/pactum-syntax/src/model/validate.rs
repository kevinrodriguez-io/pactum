use proc_macro2::{Group, TokenStream, TokenTree};
use quote::quote;
use syn::ext::IdentExt;
use syn::{Error, Ident, Path, Result};

use super::parse::{is_async_check, is_option};
use super::{companion_path, Check, Constraint, FieldInfo, PhoneLocale};

pub(crate) fn validate_fields_for_scope(
    fields: &[FieldInfo],
    constraints: &[Constraint],
    scope: Option<(&str, Option<&TokenStream>)>,
    krate: &Path,
) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for field in fields {
        if field.skipped {
            continue;
        }
        let Some(access) = field.member_access() else {
            continue;
        };
        stmts.push(validate_value_for_scope(
            &access,
            field.issue_name(),
            is_option(&field.ty),
            &field.checks,
            Some(&quote! { self }),
            None,
            false,
            scope,
            krate,
        )?);
    }
    let constraint_checks = constraint_tokens(constraints, scope.map(|(s, _)| s), krate);
    Ok(quote! {
        #(#stmts)*
        #constraint_checks
    })
}

pub(crate) fn validate_binding_fields_for_scope(
    fields: &[FieldInfo],
    idents: &[Ident],
    is_named_variant: bool,
    scope: Option<(&str, Option<&TokenStream>)>,
    krate: &Path,
) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    let variant_fields = if is_named_variant { Some(idents) } else { None };
    for (field, ident) in fields.iter().zip(idents) {
        if field.skipped {
            continue;
        }
        stmts.push(validate_value_for_scope(
            &quote! { #ident },
            field.issue_name(),
            is_option(&field.ty),
            &field.checks,
            None,
            variant_fields,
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
    owned_access: &TokenStream,
    field_name: &str,
    is_opt: bool,
    checks: &[Check],
    self_access: Option<&TokenStream>,
    variant_fields: Option<&[Ident]>,
    already_ref: bool,
    scope: Option<(&str, Option<&TokenStream>)>,
    krate: &Path,
) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    let place = if already_ref {
        quote! { #owned_access }
    } else {
        quote! { &(#owned_access) }
    };
    let filtered = sync_checks_for_scope(checks, scope.map(|(s, _)| s));
    let scope_ty = scope.and_then(|(_, ty)| ty);
    for check in filtered {
        if is_opt && !matches!(check, Check::Nested) {
            let inner = quote! { __v };
            let check_stmt = check_tokens_with_scope(
                check,
                &quote! { #field_name },
                &inner,
                self_access,
                variant_fields,
                &quote! { __issues },
                scope_ty,
                krate,
            )?;
            if already_ref {
                stmts.push(quote! {
                    if let ::core::option::Option::Some(ref __v) = *#owned_access {
                        #check_stmt
                    }
                });
            } else {
                stmts.push(quote! {
                    if let ::core::option::Option::Some(ref __v) = #owned_access {
                        #check_stmt
                    }
                });
            }
        } else if is_opt && matches!(check, Check::Nested) {
            let check_stmt = check_tokens_with_scope(
                check,
                &quote! { #field_name },
                owned_access,
                self_access,
                variant_fields,
                &quote! { __issues },
                scope_ty,
                krate,
            )?;
            stmts.push(check_stmt);
        } else {
            let check_stmt = check_tokens_with_scope(
                check,
                &quote! { #field_name },
                &place,
                self_access,
                variant_fields,
                &quote! { __issues },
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
    field_expr: &TokenStream,
    access: &TokenStream,
    self_access: Option<&TokenStream>,
    sink: &TokenStream,
    krate: &Path,
) -> Result<TokenStream> {
    check_tokens_with_scope(check, field_expr, access, self_access, None, sink, None, krate)
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn check_tokens_with_scope(
    check: &Check,
    field_expr: &TokenStream,
    access: &TokenStream,
    self_access: Option<&TokenStream>,
    variant_fields: Option<&[Ident]>,
    sink: &TokenStream,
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
            let locale_expr = if let Some(base) = self_access {
                quote! { &#base.#ident }
            } else if let Some(vfields) = variant_fields {
                if vfields.iter().any(|f| f == ident) {
                    quote! { #ident }
                } else {
                    return Err(Error::new(
                        ident.span(),
                        format!("unknown variant field `{ident}` in phone(locale = self.{ident})"),
                    ));
                }
            } else {
                return Err(Error::new(
                    ident.span(),
                    "phone(locale = self.field) requires a struct or named enum variant receiver",
                ));
            };
            quote! {
                let __r = #krate::check_phone_locale(#field_expr, #access, #locale_expr);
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
                    #field_expr, *#access, #min_t, #max_t, #after_now, #before_now, __pactum_ctx,
                );
                #push
            }
        }
        Check::List { min, max, unique } => {
            let min_t = opt_usize(*min);
            let max_t = opt_usize(*max);
            if *unique {
                quote! {
                    match #krate::list_len(#field_expr, #access, #min_t, #max_t) {
                        ::core::result::Result::Ok(()) => {
                            let __r = #krate::list_unique(#field_expr, #access);
                            #push
                        }
                        ::core::result::Result::Err(__e) => {
                            #sink.push(__e);
                        }
                    }
                }
            } else {
                quote! {
                    let __r = #krate::list_len(#field_expr, #access, #min_t, #max_t);
                    #push
                }
            }
        }
        Check::Each { checks, .. } => {
            let mut inner_stmts = Vec::new();
            let empty_field = quote! { "" };
            let local_sink = quote! { __elem_issues };
            for c in checks {
                inner_stmts.push(check_tokens_with_scope(
                    c,
                    &empty_field,
                    &quote! { __item },
                    self_access,
                    variant_fields,
                    &local_sink,
                    scope_ty,
                    krate,
                )?);
            }
            quote! {
                for (__idx, __item) in (#access).iter().enumerate() {
                    let mut __elem_issues: ::std::vec::Vec<#krate::FieldIssue> = ::std::vec::Vec::new();
                    #(#inner_stmts)*
                    if !__elem_issues.is_empty() {
                        let __elem_field = ::std::format!("{}[{__idx}]", #field_expr);
                        #sink.extend(#krate::prefix_nested(&__elem_field, __elem_issues));
                    }
                }
            }
        }
        Check::Keys { checks } => {
            let mut inner_stmts = Vec::new();
            let empty_field = quote! { "" };
            let local_sink = quote! { __key_issues };
            for c in checks {
                inner_stmts.push(check_tokens_with_scope(
                    c,
                    &empty_field,
                    &quote! { __k },
                    self_access,
                    variant_fields,
                    &local_sink,
                    scope_ty,
                    krate,
                )?);
            }
            quote! {
                for (__k, _) in (#access).iter() {
                    let mut __key_issues: ::std::vec::Vec<#krate::FieldIssue> = ::std::vec::Vec::new();
                    #(#inner_stmts)*
                    if !__key_issues.is_empty() {
                        let __prefix: &str = #field_expr;
                        let __key_field = if __prefix.is_empty() {
                            ::std::format!("{__k}")
                        } else {
                            ::std::format!("{__prefix}.{__k}")
                        };
                        #sink.extend(#krate::prefix_nested(&__key_field, __key_issues));
                    }
                }
            }
        }
        Check::Values { checks, .. } => {
            let mut inner_stmts = Vec::new();
            let empty_field = quote! { "" };
            let local_sink = quote! { __val_issues };
            for c in checks {
                inner_stmts.push(check_tokens_with_scope(
                    c,
                    &empty_field,
                    &quote! { __v_item },
                    self_access,
                    variant_fields,
                    &local_sink,
                    scope_ty,
                    krate,
                )?);
            }
            quote! {
                for (__k, __v_item) in (#access).iter() {
                    let mut __val_issues: ::std::vec::Vec<#krate::FieldIssue> = ::std::vec::Vec::new();
                    #(#inner_stmts)*
                    if !__val_issues.is_empty() {
                        let __prefix: &str = #field_expr;
                        let __val_field = if __prefix.is_empty() {
                            ::std::format!("{__k}")
                        } else {
                            ::std::format!("{__prefix}.{__k}")
                        };
                        #sink.extend(#krate::prefix_nested(&__val_field, __val_issues));
                    }
                }
            }
        }
        Check::Any(branches) => {
            let mut branch_blocks = Vec::new();
            let fname = quote! { __field_name };
            let bsink = quote! { __branch };
            for branch in branches {
                let check_stmt = check_tokens_with_scope(
                    branch,
                    &fname,
                    access,
                    self_access,
                    variant_fields,
                    &bsink,
                    scope_ty,
                    krate,
                )?;
                branch_blocks.push(quote! {
                    if !__any_ok {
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
            let fname = quote! { __field_name };
            let nsink = quote! { __not_issues };
            let inner_stmt = check_tokens_with_scope(
                inner,
                &fname,
                access,
                self_access,
                variant_fields,
                &nsink,
                scope_ty,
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
        Check::Nested => {
            if let Some(st) = scope_ty {
                quote! {
                    {
                        if let ::core::result::Result::Err(__inner) =
                            <_ as #krate::ScopedValidate<#st>>::validate_scoped_with(#access, __pactum_ctx)
                        {
                            #sink.extend(#krate::prefix_nested(#field_expr, __inner));
                        }
                    }
                }
            } else {
                quote! {
                    {
                        #[allow(unused_imports)]
                        use #krate::Validate as _;
                        if let ::core::result::Result::Err(__inner) = (#access).validate_with(__pactum_ctx) {
                            #sink.extend(#krate::prefix_nested(#field_expr, __inner));
                        }
                    }
                }
            }
        }
        Check::BoolIsTrue => quote! {
            let __r = #krate::bool_is_true(#field_expr, *#access);
            #push
        },
        Check::Rule(path) => {
            let check_fn = companion_path(path, "pactum_check");
            quote! {
                if let ::core::result::Result::Err(__rule_errs) = #check_fn(#field_expr, #access, __pactum_ctx) {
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
) -> TokenStream {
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
    quote! { #(#stmts)* }
}

pub(crate) fn variant_constraint_tokens(
    constraints: &[Constraint],
    field_idents: &[Ident],
    is_named_variant: bool,
    scope_name: Option<&str>,
    krate: &Path,
) -> TokenStream {
    let mut stmts = Vec::new();
    for c in constraints {
        if c.async_kind.is_some() || !constraint_matches_scope(c, scope_name) {
            continue;
        }
        let expr = &c.expr;
        let rewritten =
            rewrite_self_fields_tokens(quote! { #expr }, field_idents, is_named_variant);
        let code = &c.code;
        let field = &c.field;
        let reason = &c.reason;
        stmts.push(quote! {
            if !(#rewritten) {
                __issues.push(#krate::constraint_issue(#field, #code, #reason));
            }
        });
    }
    quote! { #(#stmts)* }
}

fn rewrite_self_fields_tokens(
    stream: TokenStream,
    field_idents: &[Ident],
    is_named_variant: bool,
) -> TokenStream {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let mut out = TokenStream::new();
    let mut i = 0;
    while i < tokens.len() {
        if i + 2 < tokens.len() {
            if let (TokenTree::Ident(base), TokenTree::Punct(dot)) = (&tokens[i], &tokens[i + 1]) {
                if base == "self" && dot.as_char() == '.' {
                    let next_is_call = matches!(
                        tokens.get(i + 3),
                        Some(TokenTree::Group(g)) if g.delimiter() == proc_macro2::Delimiter::Parenthesis
                    );
                    if !next_is_call {
                        match &tokens[i + 2] {
                            TokenTree::Ident(member) if is_named_variant => {
                                if let Some(bound) = field_idents
                                    .iter()
                                    .find(|f| f.unraw() == member.unraw())
                                {
                                    out.extend(quote! { (*#bound) });
                                    i += 3;
                                    continue;
                                }
                            }
                            TokenTree::Literal(lit) if !is_named_variant => {
                                if let Ok(idx) = lit.to_string().parse::<usize>() {
                                    if let Some(bound) = field_idents.get(idx) {
                                        out.extend(quote! { (*#bound) });
                                        i += 3;
                                        continue;
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        match &tokens[i] {
            TokenTree::Group(g) => {
                let inner =
                    rewrite_self_fields_tokens(g.stream(), field_idents, is_named_variant);
                let mut new_group = Group::new(g.delimiter(), inner);
                new_group.set_span(g.span());
                out.extend(std::iter::once(TokenTree::Group(new_group)));
            }
            other => {
                out.extend(std::iter::once(other.clone()));
            }
        }
        i += 1;
    }
    out
}

fn opt_usize(value: Option<usize>) -> TokenStream {
    if let Some(v) = value {
        quote! { ::core::option::Option::Some(#v) }
    } else {
        quote! { ::core::option::Option::None }
    }
}

fn opt_i64(value: Option<i64>) -> TokenStream {
    if let Some(v) = value {
        quote! { ::core::option::Option::Some(#v) }
    } else {
        quote! { ::core::option::Option::None }
    }
}

fn opt_f64(value: Option<f64>) -> TokenStream {
    if let Some(v) = value {
        quote! { ::core::option::Option::Some(#v) }
    } else {
        quote! { ::core::option::Option::None }
    }
}
