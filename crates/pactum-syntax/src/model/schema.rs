use proc_macro2::TokenStream;
use quote::quote;
use syn::{Path, Result};

use super::parse::type_name_string;
use super::{
    cfg_attr_for_feature, companion_path, Check, Constraint, FieldInfo, Norm, PhoneLocale,
};

fn feature_for_scope<'a>(
    scope: Option<&str>,
    scope_feats: &'a [(String, Option<String>)],
) -> Option<&'a str> {
    let s = scope?;
    scope_feats
        .iter()
        .find(|(name, _)| name == s)
        .and_then(|(_, f)| f.as_deref())
}

pub(crate) fn constraint_spec_tokens(
    constraints: &[Constraint],
    scope_feats: &[(String, Option<String>)],
    krate: &Path,
) -> Vec<TokenStream> {
    constraints
        .iter()
        .map(|c| {
            let code = &c.code;
            let field = &c.field;
            let expr = &c.expr;
            let detail = quote!(#expr).to_string();
            let kind = if c.async_kind.is_some() {
                "async_constraint"
            } else {
                "constraint"
            };
            let scope_expr = if let Some(s) = &c.scope {
                quote! { ::core::option::Option::Some(#s.to_string()) }
            } else {
                quote! { ::core::option::Option::None }
            };
            let cfg = cfg_attr_for_feature(feature_for_scope(c.scope.as_deref(), scope_feats));
            quote! {
                #cfg
                {
                    __inv.push(#krate::InvariantSpec {
                        code: #code.to_string(),
                        field: ::core::option::Option::Some(#field.to_string()),
                        kind: #kind.to_string(),
                        detail: #detail.to_string(),
                        scope: #scope_expr,
                    });
                }
            }
        })
        .collect()
}

pub(crate) fn opt_str_tokens(value: Option<&str>) -> TokenStream {
    if let Some(t) = value {
        quote! { ::core::option::Option::Some(#t.to_string()) }
    } else {
        quote! { ::core::option::Option::None }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn struct_schema(
    unraw_name: &str,
    fields: &[FieldInfo],
    is_unit_struct: bool,
    is_transparent: bool,
    constraints: &[Constraint],
    scope_feats: &[(String, Option<String>)],
    ts_type: Option<&str>,
    doc: Option<&str>,
    deprecated: bool,
    krate: &Path,
) -> Result<TokenStream> {
    let active_fields: Vec<&FieldInfo> = fields.iter().filter(|f| !f.skipped).collect();
    let is_newtype = is_unit_struct
        || (active_fields.len() == 1
            && (active_fields[0].tuple_index.is_some() || is_transparent));
    let kind_tokens = if is_newtype {
        quote! { #krate::ModelKind::Newtype }
    } else {
        quote! { #krate::ModelKind::Struct }
    };
    let doc_expr = opt_str_tokens(doc);
    let field_schemas = if is_unit_struct {
        vec![quote! {
            #krate::FieldSchema {
                name: ::std::string::String::new(),
                type_name: "()".to_string(),
                optional: false,
                ts_type: ::core::option::Option::None,
                doc: ::core::option::Option::None,
                deprecated: false,
                flatten: false,
                normalizers: ::std::vec::Vec::new(),
                invariants: ::std::vec::Vec::new(),
                items: ::core::option::Option::None,
                map_keys: ::core::option::Option::None,
                map_values: ::core::option::Option::None,
            }
        }]
    } else {
        field_schema_tokens(fields, scope_feats, krate)?
    };
    let field_invariants = field_invariant_tokens(fields, scope_feats, krate)?;
    let constraint_specs = constraint_spec_tokens(constraints, scope_feats, krate);
    let ts_type_expr = if let Some(t) = ts_type {
        quote! { ::core::option::Option::Some(#t.to_string()) }
    } else {
        quote! { ::core::option::Option::None }
    };
    Ok(quote! {
        {
            let __fields = ::std::vec![#(#field_schemas),*];
            let mut __inv: ::std::vec::Vec<#krate::InvariantSpec> = ::std::vec::Vec::new();
            #(#field_invariants)*
            #(#constraint_specs)*
            #krate::ModelSchema {
                name: #unraw_name.to_string(),
                kind: #kind_tokens,
                tag: ::core::option::Option::None,
                content: ::core::option::Option::None,
                untagged: false,
                ts_type: #ts_type_expr,
                doc: #doc_expr,
                deprecated: #deprecated,
                fields: __fields,
                invariants: __inv,
                variants: ::std::vec::Vec::new(),
                commands: ::std::vec::Vec::new(),
            }
        }
    })
}

pub(crate) fn norm_name(n: &Norm) -> &'static str {
    match n {
        Norm::Trim => "trim",
        Norm::Lowercase => "lowercase",
        Norm::Uppercase => "uppercase",
        Norm::StripWhitespace => "strip_whitespace",
        Norm::Clamp { .. } => "clamp",
        Norm::With(_) => "with",
        Norm::Rule(_) => "rule",
    }
}

pub(crate) fn field_schema_tokens(
    fields: &[FieldInfo],
    scope_feats: &[(String, Option<String>)],
    krate: &Path,
) -> Result<Vec<TokenStream>> {
    let mut out = Vec::new();
    for field in fields {
        if field.skipped {
            continue;
        }
        let name = &field.wire_name;
        let type_name = type_name_string(&field.ty);
        let optional = field.schema_optional();
        let doc_expr = opt_str_tokens(field.doc.as_deref());
        let deprecated = field.deprecated;
        let flatten = field.flatten;
        let norms_expr = normalizer_vec_expr(&field.norms, &field.checks, krate);
        let inv_expr =
            invariant_vec_expr_with_scopes(quote! { #name }, &field.checks, scope_feats, krate);

        let mut each_norms = Vec::new();
        let mut each_checks = Vec::new();
        let mut keys_checks = Vec::new();
        let mut vals_norms = Vec::new();
        let mut vals_checks = Vec::new();
        for c in &field.checks {
            match c {
                Check::Each { norms, checks } => {
                    each_norms.extend(norms.iter().cloned());
                    each_checks.extend(checks.iter().cloned());
                }
                Check::Keys { checks } => {
                    keys_checks.extend(checks.iter().cloned());
                }
                Check::Values { norms, checks } => {
                    vals_norms.extend(norms.iter().cloned());
                    vals_checks.extend(checks.iter().cloned());
                }
                _ => {}
            }
        }

        let items_expr = sub_schema_expr(
            if each_norms.is_empty() && each_checks.is_empty() {
                None
            } else {
                Some((each_norms.as_slice(), each_checks.as_slice()))
            },
            &format!("{name}[]"),
            "item",
            scope_feats,
            krate,
        );
        let keys_expr = sub_schema_expr(
            if keys_checks.is_empty() {
                None
            } else {
                Some((&[][..], keys_checks.as_slice()))
            },
            &format!("{name}.key"),
            "String",
            scope_feats,
            krate,
        );
        let values_expr = sub_schema_expr(
            if vals_norms.is_empty() && vals_checks.is_empty() {
                None
            } else {
                Some((vals_norms.as_slice(), vals_checks.as_slice()))
            },
            &format!("{name}.value"),
            "value",
            scope_feats,
            krate,
        );
        let ts_type_expr = if let Some(t) = field.ts_type.as_deref() {
            quote! { ::core::option::Option::Some(#t.to_string()) }
        } else {
            quote! { ::core::option::Option::None }
        };
        out.push(quote! {
            #krate::FieldSchema {
                name: #name.to_string(),
                type_name: #type_name.to_string(),
                optional: #optional,
                ts_type: #ts_type_expr,
                doc: #doc_expr,
                deprecated: #deprecated,
                flatten: #flatten,
                normalizers: #norms_expr,
                invariants: #inv_expr,
                items: #items_expr,
                map_keys: #keys_expr,
                map_values: #values_expr,
            }
        });
    }
    Ok(out)
}

fn sub_schema_expr(
    sub: Option<(&[Norm], &[Check])>,
    name: &str,
    type_name: &str,
    scope_feats: &[(String, Option<String>)],
    krate: &Path,
) -> TokenStream {
    let Some((norms, checks)) = sub else {
        return quote! { ::core::option::Option::None };
    };
    let norms_expr = normalizer_vec_expr(norms, checks, krate);
    let inv_expr = invariant_vec_expr_with_scopes(quote! { #name }, checks, scope_feats, krate);
    quote! {
        ::core::option::Option::Some(::std::boxed::Box::new(#krate::FieldSchema {
            name: #name.to_string(),
            type_name: #type_name.to_string(),
            optional: false,
            ts_type: ::core::option::Option::None,
            doc: ::core::option::Option::None,
            deprecated: false,
            flatten: false,
            normalizers: #norms_expr,
            invariants: #inv_expr,
            items: ::core::option::Option::None,
            map_keys: ::core::option::Option::None,
            map_values: ::core::option::Option::None,
        }))
    }
}

pub(crate) fn normalizer_vec_expr(
    norms: &[Norm],
    checks: &[Check],
    _krate: &Path,
) -> TokenStream {
    let mut stmts = Vec::new();
    for n in norms {
        match n {
            Norm::Rule(path) => {
                let norm_fn = companion_path(path, "pactum_normalizers");
                stmts.push(quote! { __norms.extend(#norm_fn()); });
            }
            other => {
                let s = norm_name(other);
                stmts.push(quote! { __norms.push(#s.to_string()); });
            }
        }
    }
    for c in checks {
        if let Check::Rule(path) = c {
            let norm_fn = companion_path(path, "pactum_normalizers");
            stmts.push(quote! { __norms.extend(#norm_fn()); });
        }
    }
    quote! {{
        let mut __norms: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::new();
        #(#stmts)*
        __norms
    }}
}

pub(crate) fn field_invariant_tokens(
    fields: &[FieldInfo],
    scope_feats: &[(String, Option<String>)],
    krate: &Path,
) -> Result<Vec<TokenStream>> {
    let mut out = Vec::new();
    for field in fields {
        if field.skipped {
            continue;
        }
        let name = &field.wire_name;
        let inv_expr =
            invariant_vec_expr_with_scopes(quote! { #name }, &field.checks, scope_feats, krate);
        out.push(quote! { __inv.extend(#inv_expr); });
    }
    Ok(out)
}

pub(crate) fn invariant_vec_expr(
    field_expr: TokenStream,
    checks: &[Check],
    krate: &Path,
) -> TokenStream {
    invariant_vec_expr_with_scopes(field_expr, checks, &[], krate)
}

fn invariant_vec_expr_with_scopes(
    field_expr: TokenStream,
    checks: &[Check],
    scope_feats: &[(String, Option<String>)],
    krate: &Path,
) -> TokenStream {
    let mut stmts = Vec::new();
    for check in checks {
        stmts.push(one_check_spec_stmt(
            &field_expr,
            check,
            None,
            scope_feats,
            krate,
        ));
    }
    quote! {{
        let mut __specs: ::std::vec::Vec<#krate::InvariantSpec> = ::std::vec::Vec::new();
        #(#stmts)*
        __specs
    }}
}

fn json_escape_runtime_tokens() -> TokenStream {
    quote! {
        fn __pactum_json_escape(__s: &str) -> ::std::string::String {
            let mut __out = ::std::string::String::with_capacity(__s.len() + 2);
            __out.push('"');
            for __ch in __s.chars() {
                match __ch {
                    '\\' => __out.push_str("\\\\"),
                    '"' => __out.push_str("\\\""),
                    '\n' => __out.push_str("\\n"),
                    '\r' => __out.push_str("\\r"),
                    '\t' => __out.push_str("\\t"),
                    __c if (__c as u32) < 0x20 => {
                        __out.push_str(&::std::format!("\\u{:04x}", __c as u32));
                    }
                    __c => __out.push(__c),
                }
            }
            __out.push('"');
            __out
        }
    }
}

#[allow(clippy::too_many_lines)]
fn one_check_spec_stmt(
    field_expr: &TokenStream,
    check: &Check,
    scope: Option<&str>,
    scope_feats: &[(String, Option<String>)],
    krate: &Path,
) -> TokenStream {
    let scope_expr = if let Some(s) = scope {
        quote! { ::core::option::Option::Some(#s.to_string()) }
    } else {
        quote! { ::core::option::Option::None }
    };
    let cfg = cfg_attr_for_feature(feature_for_scope(scope, scope_feats));
    let push_one = |code: &str, kind: &str, detail: String| {
        quote! {
            #cfg
            {
                __specs.push(#krate::InvariantSpec {
                    code: #code.to_string(),
                    field: ::core::option::Option::Some(#field_expr.to_string()),
                    kind: #kind.to_string(),
                    detail: #detail.to_string(),
                    scope: #scope_expr,
                });
            }
        }
    };
    match check {
        Check::String { min, max, unit } => {
            let mut s = TokenStream::new();
            if let Some(m) = min {
                s.extend(push_one(
                    "STRING_TOO_SHORT",
                    "string_min",
                    format!("min={m};unit={unit}"),
                ));
            }
            if let Some(m) = max {
                s.extend(push_one(
                    "STRING_TOO_LONG",
                    "string_max",
                    format!("max={m};unit={unit}"),
                ));
            }
            s
        }
        Check::NonEmpty => push_one("STRING_EMPTY", "non_empty", "non_empty".into()),
        Check::Ascii => push_one("STRING_NOT_ASCII", "ascii", "ascii".into()),
        Check::Alphanumeric => push_one(
            "STRING_NOT_ALPHANUMERIC",
            "alphanumeric",
            "alphanumeric".into(),
        ),
        Check::Digits => push_one("STRING_NOT_DIGITS", "digits", "digits".into()),
        Check::StartsWith(p) => push_one("STRING_PREFIX", "starts_with", p.clone()),
        Check::EndsWith(s) => push_one("STRING_SUFFIX", "ends_with", s.clone()),
        Check::OneOf(vals) => {
            let json_vals = format!(
                "[{}]",
                vals.iter()
                    .map(|v| json_quote(v))
                    .collect::<Vec<_>>()
                    .join(",")
            );
            push_one("STRING_ONE_OF", "one_of", json_vals)
        }
        Check::Email => push_one("INVALID_EMAIL", "email", "email".into()),
        Check::Phone { locale } => push_one(
            "INVALID_PHONE",
            "phone",
            match locale {
                None => "e164".into(),
                Some(PhoneLocale::Static(s)) => format!("locale={s}"),
                Some(PhoneLocale::Field(i)) => format!("locale=self.{i}"),
            },
        ),
        Check::Uuid => push_one("INVALID_UUID", "uuid", "uuid".into()),
        Check::Url { require_https } => push_one(
            "INVALID_URL",
            if *require_https { "https_url" } else { "url" },
            if *require_https {
                "https".into()
            } else {
                "http_or_https".into()
            },
        ),
        Check::Slug => push_one("INVALID_SLUG", "slug", "slug".into()),
        Check::Ipv4 => push_one("INVALID_IPV4", "ipv4", "ipv4".into()),
        Check::Ipv6 => push_one("INVALID_IPV6", "ipv6", "ipv6".into()),
        Check::Ip => push_one("INVALID_IP", "ip", "ip".into()),
        Check::Hostname => push_one("INVALID_HOSTNAME", "hostname", "hostname".into()),
        Check::Semver => push_one("INVALID_SEMVER", "semver", "semver".into()),
        Check::Hex => push_one("INVALID_HEX", "hex", "hex".into()),
        Check::Charset(spec) => push_one("STRING_INVALID_CHARSET", "charset", spec.clone()),
        Check::Number {
            min,
            max,
            gt,
            lt,
            multiple_of,
        } => {
            let mut s = TokenStream::new();
            if let Some(v) = min {
                s.extend(push_one("NUMBER_TOO_SMALL", "number_min", v.to_string()));
            }
            if let Some(v) = max {
                s.extend(push_one("NUMBER_TOO_LARGE", "number_max", v.to_string()));
            }
            if let Some(v) = gt {
                s.extend(push_one("NUMBER_NOT_GT", "number_gt", v.to_string()));
            }
            if let Some(v) = lt {
                s.extend(push_one("NUMBER_NOT_LT", "number_lt", v.to_string()));
            }
            if let Some(v) = multiple_of {
                s.extend(push_one(
                    "NUMBER_NOT_MULTIPLE",
                    "number_multiple_of",
                    v.to_string(),
                ));
            }
            s
        }
        Check::Positive => push_one("NUMBER_NOT_POSITIVE", "positive", "positive".into()),
        Check::NonNegative => push_one("NUMBER_NEGATIVE", "non_negative", "non_negative".into()),
        Check::Finite => push_one("NUMBER_NOT_FINITE", "finite", "finite".into()),
        Check::DateYmd => push_one("INVALID_DATE", "date", "ymd".into()),
        Check::DateRfc3339 => push_one("INVALID_DATE", "date", "rfc3339".into()),
        Check::TimestampMs {
            min,
            max,
            after_now,
            before_now,
        } => {
            let mut s = TokenStream::new();
            if let Some(v) = min {
                s.extend(push_one(
                    "TIMESTAMP_TOO_SMALL",
                    "timestamp_min",
                    v.to_string(),
                ));
            }
            if let Some(v) = max {
                s.extend(push_one(
                    "TIMESTAMP_TOO_LARGE",
                    "timestamp_max",
                    v.to_string(),
                ));
            }
            if *after_now {
                s.extend(push_one(
                    "TIMESTAMP_NOT_AFTER_NOW",
                    "timestamp_after_now",
                    "after_now".into(),
                ));
            }
            if *before_now {
                s.extend(push_one(
                    "TIMESTAMP_NOT_BEFORE_NOW",
                    "timestamp_before_now",
                    "before_now".into(),
                ));
            }
            s
        }
        Check::List { min, max, unique } => {
            let mut s = TokenStream::new();
            if let Some(v) = min {
                s.extend(push_one("LIST_TOO_SHORT", "list_min", v.to_string()));
            }
            if let Some(v) = max {
                s.extend(push_one("LIST_TOO_LONG", "list_max", v.to_string()));
            }
            if *unique {
                s.extend(push_one("LIST_NOT_UNIQUE", "list_unique", "unique".into()));
            }
            s
        }
        Check::Each { .. } | Check::Keys { .. } | Check::Values { .. } => TokenStream::new(),
        Check::Any(branches) => {
            let esc_fn = json_escape_runtime_tokens();
            let mut branch_exprs = Vec::new();
            for b in branches {
                let b_vec = invariant_vec_expr(quote! { __f }, std::slice::from_ref(b), krate);
                branch_exprs.push(quote! {
                    {
                        let __items = #b_vec;
                        let __parts: ::std::vec::Vec<::std::string::String> = __items
                            .iter()
                            .map(|it| {
                                ::std::format!(
                                    "{{\"code\":{},\"kind\":{},\"detail\":{}}}",
                                    __pactum_json_escape(&it.code),
                                    __pactum_json_escape(&it.kind),
                                    __pactum_json_escape(&it.detail)
                                )
                            })
                            .collect();
                        ::std::format!("[{}]", __parts.join(","))
                    }
                });
            }
            quote! {
                #cfg
                {
                    #esc_fn
                    let __f = #field_expr;
                    let __branches = ::std::vec![#(#branch_exprs),*];
                    let __detail = ::std::format!("[{}]", __branches.join(","));
                    __specs.push(#krate::InvariantSpec {
                        code: "ANY_FAILED".to_string(),
                        field: ::core::option::Option::Some(__f.to_string()),
                        kind: "any".to_string(),
                        detail: __detail,
                        scope: #scope_expr,
                    });
                }
            }
        }
        Check::Not(inner) => {
            let esc_fn = json_escape_runtime_tokens();
            let inner_vec = invariant_vec_expr(quote! { __f }, std::slice::from_ref(inner), krate);
            quote! {
                #cfg
                {
                    #esc_fn
                    let __f = #field_expr;
                    let __items = #inner_vec;
                    let __parts: ::std::vec::Vec<::std::string::String> = __items
                        .iter()
                        .map(|it| {
                            ::std::format!(
                                "{{\"code\":{},\"kind\":{},\"detail\":{}}}",
                                __pactum_json_escape(&it.code),
                                __pactum_json_escape(&it.kind),
                                __pactum_json_escape(&it.detail)
                            )
                        })
                        .collect();
                    __specs.push(#krate::InvariantSpec {
                        code: "NOT_FAILED".to_string(),
                        field: ::core::option::Option::Some(__f.to_string()),
                        kind: "not".to_string(),
                        detail: ::std::format!("[{}]", __parts.join(",")),
                        scope: #scope_expr,
                    });
                }
            }
        }
        Check::Nested => push_one("NESTED", "nested", "nested".into()),
        Check::AsyncNested => push_one("ASYNC_NESTED", "async_nested", "async_nested".into()),
        Check::BoolIsTrue => push_one("BOOL_NOT_TRUE", "bool", "is_true".into()),
        Check::Rule(path) | Check::AsyncRule { path, .. } => {
            let inv_fn = companion_path(path, "pactum_invariants");
            quote! {
                #cfg
                {
                    for mut __spec in #inv_fn(&#field_expr) {
                        __spec.scope = #scope_expr;
                        __specs.push(__spec);
                    }
                }
            }
        }
        Check::With { code, reason, .. } => push_one(code, "with", reason.clone()),
        Check::Resolve {
            method,
            code,
            reason,
            ..
        } => push_one(code, "async_check", format!("resolve:{method} ({reason})")),
        Check::AsyncWith { code, reason, .. } => push_one(code, "async_check", reason.clone()),
        Check::Scoped {
            scope: inner_scope,
            checks: inner_checks,
        } => {
            let mut s = TokenStream::new();
            for ic in inner_checks {
                s.extend(one_check_spec_stmt(
                    field_expr,
                    ic,
                    Some(inner_scope.as_str()),
                    scope_feats,
                    krate,
                ));
            }
            s
        }
    }
}

fn json_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
