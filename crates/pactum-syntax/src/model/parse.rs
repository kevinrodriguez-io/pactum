use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::parse::Parser;
use syn::{
    parse2, spanned::Spanned, Attribute, Error, Expr, Fields, Ident, Lit, Meta, Path, Result, Type,
};

use crate::scope::{parse_scope_config, parse_type_param_bounds};

use super::{
    AsyncConstraintKind, Check, Constraint, FieldInfo, Norm, PactumContainerOpts, PhoneLocale,
    RenameRule, SerdeAttrs,
};

pub(crate) fn attr_path_is(attr: &Attribute, name: &str) -> bool {
    let segs = &attr.path().segments;
    match segs.len() {
        1 => segs[0].ident == name,
        2 => (segs[0].ident == "pactum" || segs[0].ident == "pactum_annotations") && segs[1].ident == name,
        _ => false,
    }
}

pub(crate) fn reject_misplaced_field_attrs(attrs: &[Attribute], target: &str) -> Result<()> {
    for attr in attrs {
        if attr_path_is(attr, "norm") {
            return Err(Error::new_spanned(
                attr,
                format!("#[norm(...)] is only supported on fields, not on a {target}"),
            ));
        }
        if attr_path_is(attr, "check") {
            return Err(Error::new_spanned(
                attr,
                format!("#[check(...)] is only supported on fields, not on a {target}"),
            ));
        }
    }
    Ok(())
}

pub(crate) fn reject_misplaced_item_attrs(attrs: &[Attribute]) -> Result<()> {
    for attr in attrs {
        if attr_path_is(attr, "constraint") {
            return Err(Error::new_spanned(
                attr,
                "#[constraint(...)] is only supported on structs, enums, or enum variants, not on fields",
            ));
        }
        if attr_path_is(attr, "reply") {
            return Err(Error::new_spanned(
                attr,
                "#[reply(...)] is only supported on enum variants, not on fields",
            ));
        }
    }
    Ok(())
}

pub(crate) fn parse_metas(
    tokens: TokenStream,
) -> Result<syn::punctuated::Punctuated<Meta, syn::Token![,]>> {
    syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated.parse2(tokens)
}

pub(crate) fn parse_exprs(
    tokens: TokenStream,
) -> Result<syn::punctuated::Punctuated<Expr, syn::Token![,]>> {
    syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated.parse2(tokens)
}

pub(crate) fn parse_lit_strs(
    tokens: TokenStream,
) -> Result<syn::punctuated::Punctuated<syn::LitStr, syn::Token![,]>> {
    syn::punctuated::Punctuated::<syn::LitStr, syn::Token![,]>::parse_terminated.parse2(tokens)
}

pub(crate) fn parse_pactum_container_opts(attrs: &[Attribute]) -> Result<PactumContainerOpts> {
    let mut out = PactumContainerOpts {
        crate_path: None,
        unscoped_resolver: None,
        scopes: Vec::new(),
        ts_type: None,
        deprecated: false,
    };
    for attr in attrs {
        if !attr_path_is(attr, "pactum") && !attr_path_is(attr, "wire") {
            continue;
        }
        attr.parse_args_with(|input: syn::parse::ParseStream<'_>| {
            while !input.is_empty() {
                let key: Ident = input.parse()?;
                if key == "scope" {
                    let content;
                    syn::parenthesized!(content in input);
                    let sc = parse_scope_config(&content)?;
                    if let Some(existing) = out.scopes.iter_mut().find(|s| s.name == sc.name) {
                        if sc.resolver.is_some() {
                            existing.resolver = sc.resolver;
                        }
                        if sc.feature.is_some() {
                            existing.feature = sc.feature;
                        }
                        if sc.scope_type.is_some() {
                            existing.scope_type = sc.scope_type;
                        }
                    } else {
                        out.scopes.push(sc);
                    }
                } else if key == "deprecated" {
                    out.deprecated = true;
                } else {
                    input.parse::<syn::Token![=]>()?;
                    match key.to_string().as_str() {
                        "crate" => {
                            if input.peek(syn::LitStr) {
                                let s: syn::LitStr = input.parse()?;
                                out.crate_path = Some(s.parse::<Path>()?);
                            } else {
                                out.crate_path = Some(input.parse::<Path>()?);
                            }
                        }
                        "resolver" => {
                            out.unscoped_resolver = Some(parse_type_param_bounds(input)?);
                        }
                        "ts_type" => {
                            out.ts_type = Some(parse_ts_type_lit(input)?);
                        }
                        other => {
                            return Err(Error::new(
                                key.span(),
                                format!("unknown #[pactum(...)] option `{other}`"),
                            ));
                        }
                    }
                }
                if input.peek(syn::Token![,]) {
                    let _ = input.parse::<syn::Token![,]>()?;
                } else {
                    break;
                }
            }
            Ok(())
        })?;
    }
    Ok(out)
}

fn parse_ts_type_lit(input: syn::parse::ParseStream<'_>) -> Result<String> {
    let s: syn::LitStr = input.parse()?;
    let val = s.value();
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return Err(Error::new(
            s.span(),
            "ts_type must be a non-empty TypeScript type expression",
        ));
    }
    Ok(trimmed.to_string())
}

fn parse_pactum_field_opts(attrs: &[Attribute]) -> Result<(Option<String>, bool)> {
    let mut ts_type = None;
    let mut deprecated = false;
    for attr in attrs {
        if !attr_path_is(attr, "pactum") && !attr_path_is(attr, "wire") {
            continue;
        }
        attr.parse_args_with(|input: syn::parse::ParseStream<'_>| {
            while !input.is_empty() {
                let key: Ident = input.parse()?;
                if key == "deprecated" {
                    deprecated = true;
                    if input.peek(syn::Token![,]) {
                        let _ = input.parse::<syn::Token![,]>()?;
                        continue;
                    }
                    break;
                }
                input.parse::<syn::Token![=]>()?;
                match key.to_string().as_str() {
                    "ts_type" => {
                        ts_type = Some(parse_ts_type_lit(input)?);
                    }
                    other => {
                        return Err(Error::new(
                            key.span(),
                            format!("unknown field #[pactum(...)] option `{other}`"),
                        ));
                    }
                }
                if input.peek(syn::Token![,]) {
                    let _ = input.parse::<syn::Token![,]>()?;
                } else {
                    break;
                }
            }
            Ok(())
        })?;
    }
    Ok((ts_type, deprecated))
}

/// Collect `///` documentation (`#[doc = "..."]`) into a single trimmed string.
pub(crate) fn extract_doc(attrs: &[Attribute]) -> Option<String> {
    let mut lines: Vec<String> = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            continue;
        }
        if let Meta::NameValue(nv) = &attr.meta {
            if let Expr::Lit(syn::ExprLit {
                lit: Lit::Str(s), ..
            }) = &nv.value
            {
                let raw = s.value();
                for line in raw.split('\n') {
                    lines.push(
                        line.strip_prefix(' ')
                            .unwrap_or(line)
                            .trim_end()
                            .to_string(),
                    );
                }
            }
        }
    }
    while lines.first().is_some_and(String::is_empty) {
        lines.remove(0);
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

/// True when the item carries `#[deprecated]` / `#[deprecated(...)]` or a bare
/// `deprecated` option inside `#[pactum(...)]` / `#[wire(...)]` (any position).
pub(crate) fn is_deprecated(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        if a.path().is_ident("deprecated") {
            return true;
        }
        if !attr_path_is(a, "pactum") && !attr_path_is(a, "wire") {
            return false;
        }
        let Meta::List(list) = &a.meta else {
            return false;
        };
        let mut segment: Vec<proc_macro2::TokenTree> = Vec::new();
        let is_bare = |seg: &[proc_macro2::TokenTree]| {
            matches!(seg, [proc_macro2::TokenTree::Ident(i)] if i == "deprecated")
        };
        for tt in list.tokens.clone() {
            if matches!(&tt, proc_macro2::TokenTree::Punct(p) if p.as_char() == ',') {
                if is_bare(&segment) {
                    return true;
                }
                segment.clear();
            } else {
                segment.push(tt);
            }
        }
        is_bare(&segment)
    })
}

fn lit_str(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(syn::ExprLit {
            lit: Lit::Str(s), ..
        }) => Some(s.value()),
        _ => None,
    }
}

fn parse_i64_expr(expr: &Expr) -> Result<i64> {
    match expr {
        Expr::Lit(syn::ExprLit {
            lit: Lit::Int(i), ..
        }) => i
            .base10_parse::<i64>()
            .map_err(|_| Error::new_spanned(expr, "integer literal out of i64 range")),
        Expr::Unary(syn::ExprUnary {
            op: syn::UnOp::Neg(_),
            expr: inner,
            ..
        }) => {
            if let Expr::Lit(syn::ExprLit {
                lit: Lit::Int(i), ..
            }) = &**inner
            {
                let v = i
                    .base10_parse::<i128>()
                    .map_err(|_| Error::new_spanned(expr, "integer literal out of i64 range"))?;
                return i64::try_from(-v)
                    .map_err(|_| Error::new_spanned(expr, "integer literal out of i64 range"));
            }
            Err(Error::new_spanned(expr, "expected integer literal"))
        }
        _ => Err(Error::new_spanned(expr, "expected integer literal")),
    }
}

fn parse_usize_expr(expr: &Expr) -> Result<usize> {
    match expr {
        Expr::Lit(syn::ExprLit {
            lit: Lit::Int(i), ..
        }) => i
            .base10_parse::<usize>()
            .map_err(|_| Error::new_spanned(expr, "expected non-negative integer literal")),
        _ => Err(Error::new_spanned(
            expr,
            "expected non-negative integer literal",
        )),
    }
}

fn parse_f64_expr(expr: &Expr) -> Result<f64> {
    match expr {
        Expr::Lit(syn::ExprLit {
            lit: Lit::Float(f), ..
        }) => {
            let v: f64 = f
                .base10_parse()
                .map_err(|_| Error::new_spanned(expr, "invalid float literal"))?;
            if !v.is_finite() {
                return Err(Error::new_spanned(expr, "numeric bound must be finite"));
            }
            Ok(v)
        }
        Expr::Lit(syn::ExprLit {
            lit: Lit::Int(i), ..
        }) => {
            let v: f64 = i
                .base10_digits()
                .parse::<f64>()
                .map_err(|_| Error::new_spanned(expr, "invalid numeric literal"))?;
            if !v.is_finite() {
                return Err(Error::new_spanned(expr, "numeric bound must be finite"));
            }
            Ok(v)
        }
        Expr::Unary(syn::ExprUnary {
            op: syn::UnOp::Neg(_),
            expr: inner,
            ..
        }) => Ok(-parse_f64_expr(inner)?),
        _ => Err(Error::new_spanned(expr, "expected numeric literal")),
    }
}

pub(crate) fn type_name_string(ty: &Type) -> String {
    quote!(#ty).to_string().replace(' ', "")
}

pub(crate) fn is_option(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Option")
    )
}

pub(crate) fn field_ident(index: usize, ident: Option<&Ident>) -> Ident {
    ident
        .cloned()
        .unwrap_or_else(|| format_ident!("field_{index}"))
}

pub(crate) fn parse_serde_attrs(attrs: &[Attribute]) -> SerdeAttrs {
    let mut out = SerdeAttrs::default();
    for attr in attrs {
        if !attr.path().is_ident("serde") {
            continue;
        }
        let Ok(metas) = attr.parse_args_with(
            syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated,
        ) else {
            continue;
        };
        for meta in metas {
            match meta {
                Meta::NameValue(nv) => {
                    if nv.path.is_ident("rename") {
                        if let Some(s) = lit_str(&nv.value) {
                            out.rename = Some(s);
                        }
                    } else if nv.path.is_ident("rename_all") {
                        if let Some(s) = lit_str(&nv.value) {
                            if let Some(rule) = RenameRule::from_str(&s) {
                                out.rename_all = rule;
                            }
                        }
                    } else if nv.path.is_ident("rename_all_fields") {
                        if let Some(s) = lit_str(&nv.value) {
                            if let Some(rule) = RenameRule::from_str(&s) {
                                out.rename_all_fields = Some(rule);
                            }
                        }
                    } else if nv.path.is_ident("tag") {
                        if let Some(s) = lit_str(&nv.value) {
                            out.tag = Some(s);
                        }
                    } else if nv.path.is_ident("content") {
                        if let Some(s) = lit_str(&nv.value) {
                            out.content = Some(s);
                        }
                    } else if nv.path.is_ident("skip_serializing_if") {
                        out.skip_serializing_if = true;
                    } else if nv.path.is_ident("default") {
                        out.default = true;
                    }
                }
                Meta::List(list) if list.path.is_ident("rename") => {
                    if let Ok(inner) = parse_metas(list.tokens) {
                        for m in inner {
                            if let Meta::NameValue(nv) = m {
                                if nv.path.is_ident("serialize") || nv.path.is_ident("deserialize")
                                {
                                    if let Some(s) = lit_str(&nv.value) {
                                        out.rename.get_or_insert(s);
                                    }
                                }
                            }
                        }
                    }
                }
                Meta::Path(path) if path.is_ident("untagged") => {
                    out.untagged = true;
                }
                Meta::Path(path) if path.is_ident("transparent") => {
                    out.transparent = true;
                }
                Meta::Path(path) if path.is_ident("skip") => {
                    out.skip = true;
                }
                Meta::Path(path) if path.is_ident("skip_serializing") => {
                    out.skip_serializing = true;
                }
                Meta::Path(path) if path.is_ident("skip_deserializing") => {
                    out.skip_deserializing = true;
                }
                Meta::Path(path) if path.is_ident("default") => {
                    out.default = true;
                }
                Meta::Path(path) if path.is_ident("flatten") => {
                    out.flatten = true;
                }
                _ => {}
            }
        }
    }
    if out.skip_serializing && out.skip_deserializing {
        out.skip = true;
    }
    out
}

pub(crate) fn collect_fields(
    fields: &Fields,
    container_rename: RenameRule,
    container_default: bool,
) -> Result<Vec<FieldInfo>> {
    match fields {
        Fields::Named(named) => named
            .named
            .iter()
            .map(|f| {
                reject_misplaced_item_attrs(&f.attrs)?;
                let ident = f.ident.clone();
                let rust_name = ident
                    .as_ref()
                    .map(|i| i.unraw().to_string())
                    .unwrap_or_default();
                let f_serde = parse_serde_attrs(&f.attrs);
                let wire_name = f_serde
                    .rename
                    .unwrap_or_else(|| container_rename.apply_field(&rust_name));
                let (ts_type, pactum_deprecated) = parse_pactum_field_opts(&f.attrs)?;
                Ok(FieldInfo {
                    ident,
                    tuple_index: None,
                    wire_name,
                    ty: f.ty.clone(),
                    skipped: f_serde.skip,
                    skip_serializing_if: f_serde.skip_serializing_if || f_serde.skip_serializing,
                    has_default: f_serde.default || container_default || f_serde.skip_deserializing,
                    flatten: f_serde.flatten,
                    doc: extract_doc(&f.attrs),
                    deprecated: pactum_deprecated || is_deprecated(&f.attrs),
                    ts_type,
                    norms: parse_norms(&f.attrs)?,
                    checks: parse_checks(&f.attrs)?,
                })
            })
            .collect(),
        Fields::Unit => Ok(Vec::new()),
        Fields::Unnamed(u) if u.unnamed.len() == 1 => {
            let f = &u.unnamed[0];
            reject_misplaced_item_attrs(&f.attrs)?;
            let f_serde = parse_serde_attrs(&f.attrs);
            let (ts_type, pactum_deprecated) = parse_pactum_field_opts(&f.attrs)?;
            Ok(vec![FieldInfo {
                ident: None,
                tuple_index: Some(0),
                wire_name: String::new(),
                ty: f.ty.clone(),
                skipped: f_serde.skip,
                skip_serializing_if: f_serde.skip_serializing_if || f_serde.skip_serializing,
                has_default: f_serde.default || container_default || f_serde.skip_deserializing,
                flatten: false,
                doc: extract_doc(&f.attrs),
                deprecated: pactum_deprecated || is_deprecated(&f.attrs),
                ts_type,
                norms: parse_norms(&f.attrs)?,
                checks: parse_checks(&f.attrs)?,
            }])
        }
        Fields::Unnamed(_) => Err(Error::new(
            fields.span(),
            "Model only supports named fields, unit structs, or single-field newtype structs",
        )),
    }
}

pub(crate) fn collect_unnamed_fields(fields: &syn::FieldsUnnamed) -> Result<Vec<FieldInfo>> {
    fields
        .unnamed
        .iter()
        .enumerate()
        .map(|(i, f)| {
            reject_misplaced_item_attrs(&f.attrs)?;
            let f_serde = parse_serde_attrs(&f.attrs);
            let (ts_type, pactum_deprecated) = parse_pactum_field_opts(&f.attrs)?;
            Ok(FieldInfo {
                ident: None,
                tuple_index: None,
                wire_name: format!("field_{i}"),
                ty: f.ty.clone(),
                skipped: f_serde.skip,
                skip_serializing_if: f_serde.skip_serializing_if || f_serde.skip_serializing,
                has_default: f_serde.default || f_serde.skip_deserializing,
                flatten: false,
                doc: extract_doc(&f.attrs),
                deprecated: pactum_deprecated || is_deprecated(&f.attrs),
                ts_type,
                norms: parse_norms(&f.attrs)?,
                checks: parse_checks(&f.attrs)?,
            })
        })
        .collect()
}

pub(crate) fn parse_norms(attrs: &[Attribute]) -> Result<Vec<Norm>> {
    let mut out = Vec::new();
    for attr in attrs {
        if !attr_path_is(attr, "norm") {
            continue;
        }
        let metas = attr.parse_args_with(
            syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated,
        )?;
        for item in metas {
            out.push(parse_one_norm(item)?);
        }
    }
    Ok(out)
}

pub(crate) fn parse_one_norm(item: Meta) -> Result<Norm> {
    match item {
        Meta::Path(path) if path.is_ident("trim") => Ok(Norm::Trim),
        Meta::Path(path) if path.is_ident("lowercase") => Ok(Norm::Lowercase),
        Meta::Path(path) if path.is_ident("uppercase") => Ok(Norm::Uppercase),
        Meta::Path(path) if path.is_ident("strip_whitespace") => Ok(Norm::StripWhitespace),
        Meta::List(list) if list.path.is_ident("clamp") => {
            let args = parse_nv_list(&list.tokens)?;
            args.ensure_allowed(&["min", "max"], &[], "clamp(...)")?;
            let min = args
                .float("min")?
                .ok_or_else(|| Error::new(list.span(), "clamp(...) requires `min = ...`"))?;
            let max = args
                .float("max")?
                .ok_or_else(|| Error::new(list.span(), "clamp(...) requires `max = ...`"))?;
            if min > max {
                return Err(Error::new(
                    list.span(),
                    "clamp(...) requires `min <= max`",
                ));
            }
            Ok(Norm::Clamp { min, max })
        }
        Meta::NameValue(nv) if nv.path.is_ident("with") => Ok(Norm::With(Box::new(nv.value))),
        Meta::List(list) if list.path.is_ident("with") => {
            let expr: Expr = parse2(list.tokens.clone())?;
            Ok(Norm::With(Box::new(expr)))
        }
        Meta::NameValue(nv) if nv.path.is_ident("rule") => {
            let Expr::Path(path) = nv.value else {
                return Err(Error::new_spanned(nv.value, "rule expects a path"));
            };
            Ok(Norm::Rule(path.path))
        }
        other => Err(Error::new_spanned(other, "unknown norm")),
    }
}

pub(crate) fn parse_checks(attrs: &[Attribute]) -> Result<Vec<Check>> {
    let mut out = Vec::new();
    for attr in attrs {
        if !attr_path_is(attr, "check") {
            continue;
        }
        let metas = attr.parse_args_with(
            syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated,
        )?;
        for item in metas {
            out.push(parse_one_check(item)?);
        }
    }
    Ok(out)
}

#[allow(clippy::too_many_lines)]
pub(crate) fn parse_one_check(meta: Meta) -> Result<Check> {
    match meta {
        Meta::Path(path) if path.is_ident("email") => Ok(Check::Email),
        Meta::Path(path) if path.is_ident("phone") => Ok(Check::Phone { locale: None }),
        Meta::Path(path) if path.is_ident("uuid") => Ok(Check::Uuid),
        Meta::Path(path) if path.is_ident("url") => Ok(Check::Url {
            require_https: false,
        }),
        Meta::Path(path) if path.is_ident("https_url") => Ok(Check::Url {
            require_https: true,
        }),
        Meta::Path(path) if path.is_ident("slug") => Ok(Check::Slug),
        Meta::Path(path) if path.is_ident("ipv4") => Ok(Check::Ipv4),
        Meta::Path(path) if path.is_ident("ipv6") => Ok(Check::Ipv6),
        Meta::Path(path) if path.is_ident("ip") => Ok(Check::Ip),
        Meta::Path(path) if path.is_ident("hostname") => Ok(Check::Hostname),
        Meta::Path(path) if path.is_ident("semver") => Ok(Check::Semver),
        Meta::Path(path) if path.is_ident("hex") => Ok(Check::Hex),
        Meta::Path(path) if path.is_ident("non_empty") => Ok(Check::NonEmpty),
        Meta::Path(path) if path.is_ident("ascii") => Ok(Check::Ascii),
        Meta::Path(path) if path.is_ident("alphanumeric") => Ok(Check::Alphanumeric),
        Meta::Path(path) if path.is_ident("digits") => Ok(Check::Digits),
        Meta::Path(path) if path.is_ident("positive") => Ok(Check::Positive),
        Meta::Path(path) if path.is_ident("non_negative") => Ok(Check::NonNegative),
        Meta::Path(path) if path.is_ident("finite") => Ok(Check::Finite),
        Meta::Path(path) if path.is_ident("nested") => Ok(Check::Nested),
        Meta::List(list) if list.path.is_ident("charset") => {
            let s = parse2::<syn::LitStr>(list.tokens.clone())?;
            Ok(Check::Charset(s.value()))
        }
        Meta::List(list) if list.path.is_ident("string") => {
            let args = parse_nv_list(&list.tokens)?;
            args.ensure_allowed(&["min", "max", "unit"], &[], "string(...)")?;
            let min = args.usize("min")?;
            let max = args.usize("max")?;
            if let (Some(lo), Some(hi)) = (min, max) {
                if lo > hi {
                    return Err(Error::new(
                        list.span(),
                        "string(...) requires `min <= max`",
                    ));
                }
            }
            let unit = args
                .str("unit")?
                .unwrap_or_else(|| "chars".to_string());
            if !matches!(unit.as_str(), "chars" | "bytes" | "utf16") {
                return Err(Error::new(
                    list.span(),
                    format!("unknown string unit `{unit}` (expected \"chars\", \"bytes\", or \"utf16\")"),
                ));
            }
            Ok(Check::String { min, max, unit })
        }
        Meta::List(list) if list.path.is_ident("phone") => {
            let args = parse_nv_list(&list.tokens)?;
            args.ensure_allowed(&["locale"], &[], "phone(...)")?;
            let locale = if let Some((_, expr)) = args.find("locale") {
                if let Some(s) = lit_str(expr) {
                    Some(PhoneLocale::Static(s))
                } else if let Some(ident) = expr_as_self_field(expr) {
                    Some(PhoneLocale::Field(ident))
                } else {
                    return Err(Error::new_spanned(
                        expr,
                        "phone(locale = ...) expects a string literal or `self.<field>`",
                    ));
                }
            } else {
                None
            };
            Ok(Check::Phone { locale })
        }
        Meta::List(list) if list.path.is_ident("number") => {
            let args = parse_nv_list(&list.tokens)?;
            args.ensure_allowed(
                &["min", "max", "gt", "lt", "multiple_of"],
                &[],
                "number(...)",
            )?;
            let min = args.float("min")?;
            let max = args.float("max")?;
            let gt = args.float("gt")?;
            let lt = args.float("lt")?;
            let multiple_of = args.int("multiple_of")?;
            if let (Some(lo), Some(hi)) = (min, max) {
                if lo > hi {
                    return Err(Error::new(list.span(), "number(...) requires `min <= max`"));
                }
            }
            if let (Some(lo), Some(hi)) = (gt, lt) {
                if lo >= hi {
                    return Err(Error::new(list.span(), "number(...) requires `gt < lt`"));
                }
            }
            if multiple_of == Some(0) {
                return Err(Error::new(
                    list.span(),
                    "number(...) `multiple_of` cannot be 0",
                ));
            }
            Ok(Check::Number {
                min,
                max,
                gt,
                lt,
                multiple_of,
            })
        }
        Meta::List(list) if list.path.is_ident("date") => {
            let ident: Ident = parse2(list.tokens.clone())
                .map_err(|_| Error::new(list.span(), "date(...) expects `ymd` or `rfc3339`"))?;
            if ident == "ymd" {
                Ok(Check::DateYmd)
            } else if ident == "rfc3339" {
                Ok(Check::DateRfc3339)
            } else {
                Err(Error::new(ident.span(), "date(...) expects `ymd` or `rfc3339`"))
            }
        }
        Meta::List(list) if list.path.is_ident("timestamp_ms") => {
            let args = parse_nv_list(&list.tokens)?;
            args.ensure_allowed(
                &["min", "max", "after_now", "before_now"],
                &["after_now", "before_now"],
                "timestamp_ms(...)",
            )?;
            let min = args.int("min")?;
            let max = args.int("max")?;
            if let (Some(lo), Some(hi)) = (min, max) {
                if lo > hi {
                    return Err(Error::new(
                        list.span(),
                        "timestamp_ms(...) requires `min <= max`",
                    ));
                }
            }
            Ok(Check::TimestampMs {
                min,
                max,
                after_now: args.flag("after_now")?,
                before_now: args.flag("before_now")?,
            })
        }
        Meta::List(list) if list.path.is_ident("list") => {
            let args = parse_nv_list(&list.tokens)?;
            args.ensure_allowed(&["min", "max", "unique"], &["unique"], "list(...)")?;
            let min = args.usize("min")?;
            let max = args.usize("max")?;
            if let (Some(lo), Some(hi)) = (min, max) {
                if lo > hi {
                    return Err(Error::new(list.span(), "list(...) requires `min <= max`"));
                }
            }
            Ok(Check::List {
                min,
                max,
                unique: args.flag("unique")?,
            })
        }
        Meta::List(list) if list.path.is_ident("each") => {
            let (norms, checks) = parse_pipeline_items(&list.tokens)?;
            reject_async_or_scoped(&checks, list.span(), "each(...)")?;
            Ok(Check::Each { norms, checks })
        }
        Meta::List(list) if list.path.is_ident("keys") => {
            let (norms, checks) = parse_pipeline_items(&list.tokens)?;
            if !norms.is_empty() {
                return Err(Error::new(list.span(), "keys(...) cannot contain norm(...)"));
            }
            reject_async_or_scoped(&checks, list.span(), "keys(...)")?;
            Ok(Check::Keys { checks })
        }
        Meta::List(list) if list.path.is_ident("values") => {
            let (norms, checks) = parse_pipeline_items(&list.tokens)?;
            reject_async_or_scoped(&checks, list.span(), "values(...)")?;
            Ok(Check::Values { norms, checks })
        }
        Meta::List(list) if list.path.is_ident("any") => {
            let metas = parse_metas(list.tokens.clone())?;
            let mut branches = Vec::new();
            for m in metas {
                branches.push(parse_one_check(m)?);
            }
            if branches.is_empty() {
                return Err(Error::new(list.span(), "any(...) needs at least one check"));
            }
            reject_async_or_scoped(&branches, list.span(), "any(...)")?;
            Ok(Check::Any(branches))
        }
        Meta::List(list) if list.path.is_ident("not") => {
            let inner: Meta = parse2(list.tokens.clone())?;
            let parsed = parse_one_check(inner)?;
            reject_async_or_scoped(std::slice::from_ref(&parsed), list.span(), "not(...)")?;
            Ok(Check::Not(Box::new(parsed)))
        }
        Meta::List(list) if list.path.is_ident("bool") => {
            let ident: Ident = parse2(list.tokens.clone())
                .map_err(|_| Error::new(list.span(), "bool(...) expects `is_true`"))?;
            if ident == "is_true" {
                Ok(Check::BoolIsTrue)
            } else {
                Err(Error::new(ident.span(), "bool(...) expects `is_true`"))
            }
        }
        Meta::List(list) if list.path.is_ident("starts_with") => {
            let s = parse2::<syn::LitStr>(list.tokens.clone())?;
            Ok(Check::StartsWith(s.value()))
        }
        Meta::List(list) if list.path.is_ident("ends_with") => {
            let s = parse2::<syn::LitStr>(list.tokens.clone())?;
            Ok(Check::EndsWith(s.value()))
        }
        Meta::List(list) if list.path.is_ident("one_of") => {
            let punct = parse_lit_strs(list.tokens.clone())?;
            Ok(Check::OneOf(punct.iter().map(syn::LitStr::value).collect()))
        }
        Meta::NameValue(nv) if nv.path.is_ident("rule") => {
            let Expr::Path(path) = &nv.value else {
                return Err(Error::new_spanned(&nv.value, "rule expects a path"));
            };
            Ok(Check::Rule(path.path.clone()))
        }
        Meta::List(list) if list.path.is_ident("rule") => {
            let path: Path = parse2(list.tokens.clone())?;
            Ok(Check::Rule(path))
        }
        Meta::NameValue(nv) if nv.path.is_ident("with") => Ok(Check::With {
            func: Box::new(nv.value),
            code: "CUSTOM_CHECK".to_string(),
            reason: "custom check failed".to_string(),
        }),
        Meta::List(list) if list.path.is_ident("with") => parse_with_check(&list, &list.tokens),
        Meta::List(list) if list.path.is_ident("refine") => parse_with_check(&list, &list.tokens),
        Meta::Path(path) if path.is_ident("async_nested") => Ok(Check::AsyncNested),
        Meta::NameValue(nv) if nv.path.is_ident("async_rule") => {
            let Expr::Path(path) = &nv.value else {
                return Err(Error::new_spanned(&nv.value, "async_rule expects a path"));
            };
            Ok(Check::AsyncRule {
                path: path.path.clone(),
                always: false,
            })
        }
        Meta::List(list) if list.path.is_ident("async_rule") => {
            parse_async_rule_check(&list, &list.tokens)
        }
        Meta::List(list) if list.path.is_ident("resolve") => {
            parse_resolve_check(&list, &list.tokens)
        }
        Meta::List(list) if list.path.is_ident("async_with") => {
            parse_async_with_check(&list, &list.tokens)
        }
        Meta::List(list) if list.path.is_ident("server") || list.path.is_ident("client") => {
            let scope = list.path.get_ident().unwrap().to_string();
            let metas = parse_metas(list.tokens.clone())?;
            let mut checks = Vec::new();
            for m in metas {
                let c = parse_one_check(m)?;
                if matches!(c, Check::Scoped { .. } | Check::AsyncNested) {
                    return Err(Error::new_spanned(
                        list,
                        "cannot nest scope(...) or async_nested inside a scoped check",
                    ));
                }
                checks.push(c);
            }
            Ok(Check::Scoped { scope, checks })
        }
        Meta::List(list) if list.path.is_ident("scope") => parse_scoped_check(&list),
        other => Err(Error::new_spanned(other, "unknown check")),
    }
}

pub(crate) fn is_async_check(c: &Check) -> bool {
    match c {
        Check::Resolve { .. }
        | Check::AsyncWith { .. }
        | Check::AsyncRule { .. }
        | Check::AsyncNested => true,
        Check::Scoped { checks, .. } => checks.iter().any(is_async_check),
        _ => false,
    }
}

fn reject_async_or_scoped(checks: &[Check], span: proc_macro2::Span, ctx_name: &str) -> Result<()> {
    for c in checks {
        if is_async_check(c) || matches!(c, Check::Scoped { .. }) {
            return Err(Error::new(
                span,
                format!("async or scoped checks are not supported inside {ctx_name}"),
            ));
        }
    }
    Ok(())
}

fn parse_scoped_check(list: &syn::MetaList) -> Result<Check> {
    list.parse_args_with(|input: syn::parse::ParseStream<'_>| {
        let scope_ident: Ident = input.parse()?;
        input.parse::<syn::Token![,]>()?;
        let metas = syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated(input)?;
        let mut checks = Vec::new();
        for m in metas {
            let c = parse_one_check(m)?;
            if matches!(c, Check::Scoped { .. } | Check::AsyncNested) {
                return Err(Error::new_spanned(
                    list,
                    "cannot nest scope(...) or async_nested inside scope(...)",
                ));
            }
            checks.push(c);
        }
        Ok(Check::Scoped {
            scope: scope_ident.to_string(),
            checks,
        })
    })
}

fn parse_bool_lit(expr: &Expr) -> Result<bool> {
    match expr {
        Expr::Lit(syn::ExprLit {
            lit: Lit::Bool(b), ..
        }) => Ok(b.value()),
        _ => Err(Error::new_spanned(expr, "expected boolean literal")),
    }
}

fn expr_as_self_field(expr: &Expr) -> Option<Ident> {
    if let Expr::Field(f) = expr {
        if let Expr::Path(base) = &*f.base {
            if base.path.is_ident("self") {
                if let syn::Member::Named(ident) = &f.member {
                    return Some(ident.clone());
                }
            }
        }
    }
    None
}

fn parse_resolve_check(list: &syn::MetaList, tokens: &TokenStream) -> Result<Check> {
    let exprs = parse_exprs(tokens.clone())?;
    let mut target: Option<Path> = None;
    let mut code = "ASYNC_CHECK_FAILED".to_string();
    let mut reason = "async check failed".to_string();
    let mut always = false;
    for (idx, item) in exprs.into_iter().enumerate() {
        if idx == 0 {
            let Expr::Path(p) = item else {
                return Err(Error::new_spanned(
                    item,
                    "resolve(...) expects a method identifier or scope::method",
                ));
            };
            target = Some(p.path);
            continue;
        }
        if let Expr::Assign(assign) = item {
            let key = match &*assign.left {
                Expr::Path(p) => p.path.get_ident().map(ToString::to_string),
                _ => None,
            };
            match key.as_deref() {
                Some("code") => {
                    code = lit_str(&assign.right).ok_or_else(|| {
                        Error::new_spanned(&assign.right, "expected string literal")
                    })?;
                }
                Some("reason") => {
                    reason = lit_str(&assign.right).ok_or_else(|| {
                        Error::new_spanned(&assign.right, "expected string literal")
                    })?;
                }
                Some("always") => {
                    always = parse_bool_lit(&assign.right)?;
                }
                Some(other) => {
                    return Err(Error::new_spanned(
                        assign,
                        format!("unknown resolve key {other}"),
                    ))
                }
                None => return Err(Error::new_spanned(assign.left, "expected code/reason/always")),
            }
        } else {
            return Err(Error::new_spanned(
                item,
                "expected code = ..., reason = ..., or always = ...",
            ));
        }
    }
    let path = target.ok_or_else(|| Error::new_spanned(list, "resolve(...) needs a method"))?;
    match path.segments.len() {
        1 => Ok(Check::Resolve {
            method: path.segments[0].ident.clone(),
            code,
            reason,
            always,
        }),
        2 => {
            let scope = path.segments[0].ident.to_string();
            let method = path.segments[1].ident.clone();
            Ok(Check::Scoped {
                scope,
                checks: vec![Check::Resolve {
                    method,
                    code,
                    reason,
                    always,
                }],
            })
        }
        _ => Err(Error::new_spanned(
            path,
            "resolve(...) expects `method` or `scope::method`",
        )),
    }
}

fn parse_async_with_check(list: &syn::MetaList, tokens: &TokenStream) -> Result<Check> {
    let exprs = parse_exprs(tokens.clone())?;
    let mut func: Option<Expr> = None;
    let mut code = "ASYNC_CHECK_FAILED".to_string();
    let mut reason = "async check failed".to_string();
    let mut always = false;
    for (idx, item) in exprs.into_iter().enumerate() {
        if idx == 0 {
            func = Some(item);
            continue;
        }
        if let Expr::Assign(assign) = item {
            let key = match &*assign.left {
                Expr::Path(p) => p.path.get_ident().map(ToString::to_string),
                _ => None,
            };
            match key.as_deref() {
                Some("code") => {
                    code = lit_str(&assign.right).ok_or_else(|| {
                        Error::new_spanned(&assign.right, "expected string literal")
                    })?;
                }
                Some("reason") => {
                    reason = lit_str(&assign.right).ok_or_else(|| {
                        Error::new_spanned(&assign.right, "expected string literal")
                    })?;
                }
                Some("always") => {
                    always = parse_bool_lit(&assign.right)?;
                }
                Some(other) => {
                    return Err(Error::new_spanned(
                        assign,
                        format!("unknown async_with key {other}"),
                    ))
                }
                None => return Err(Error::new_spanned(assign.left, "expected code/reason/always")),
            }
        } else {
            return Err(Error::new_spanned(
                item,
                "expected code = ..., reason = ..., or always = ...",
            ));
        }
    }
    let func = func.ok_or_else(|| Error::new_spanned(list, "async_with(...) needs a function"))?;
    Ok(Check::AsyncWith {
        func: Box::new(func),
        code,
        reason,
        always,
    })
}

fn parse_async_rule_check(list: &syn::MetaList, tokens: &TokenStream) -> Result<Check> {
    let exprs = parse_exprs(tokens.clone())?;
    let mut rule_path: Option<Path> = None;
    let mut always = false;
    for (idx, item) in exprs.into_iter().enumerate() {
        if idx == 0 {
            let Expr::Path(p) = item else {
                return Err(Error::new_spanned(item, "async_rule(...) expects a path"));
            };
            rule_path = Some(p.path);
            continue;
        }
        if let Expr::Assign(assign) = item {
            let key = match &*assign.left {
                Expr::Path(p) => p.path.get_ident().map(ToString::to_string),
                _ => None,
            };
            if key.as_deref() == Some("always") {
                always = parse_bool_lit(&assign.right)?;
            } else {
                return Err(Error::new_spanned(
                    assign,
                    "async_rule(...) only accepts always = true|false",
                ));
            }
        } else {
            return Err(Error::new_spanned(item, "expected always = true|false"));
        }
    }
    let path = rule_path.ok_or_else(|| Error::new_spanned(list, "async_rule(...) needs a path"))?;
    Ok(Check::AsyncRule { path, always })
}

pub(crate) fn parse_pipeline_items(tokens: &TokenStream) -> Result<(Vec<Norm>, Vec<Check>)> {
    let metas = parse_metas(tokens.clone())?;
    let mut norms = Vec::new();
    let mut checks = Vec::new();
    for item in metas {
        match item {
            Meta::List(list) if list.path.is_ident("norm") => {
                let inner = parse_metas(list.tokens.clone())?;
                for n in inner {
                    norms.push(parse_one_norm(n)?);
                }
            }
            Meta::List(list) if list.path.is_ident("check") => {
                let inner = parse_metas(list.tokens.clone())?;
                for c in inner {
                    checks.push(parse_one_check(c)?);
                }
            }
            other => {
                checks.push(parse_one_check(other)?);
            }
        }
    }
    Ok((norms, checks))
}

fn parse_with_check(list: &syn::MetaList, tokens: &TokenStream) -> Result<Check> {
    let exprs = parse_exprs(tokens.clone())?;
    let mut func: Option<Expr> = None;
    let mut code = "CUSTOM_CHECK".to_string();
    let mut reason = "custom check failed".to_string();
    for (idx, item) in exprs.into_iter().enumerate() {
        if idx == 0 {
            func = Some(item);
            continue;
        }
        if let Expr::Assign(assign) = item {
            let key = match &*assign.left {
                Expr::Path(p) => p.path.get_ident().map(ToString::to_string),
                _ => None,
            };
            let val = lit_str(&assign.right)
                .ok_or_else(|| Error::new_spanned(&assign.right, "expected string literal"))?;
            match key.as_deref() {
                Some("code") => code = val,
                Some("reason") => reason = val,
                Some(other) => {
                    return Err(Error::new_spanned(
                        assign,
                        format!("unknown with key {other}"),
                    ))
                }
                None => return Err(Error::new_spanned(assign.left, "expected code or reason")),
            }
        } else {
            return Err(Error::new_spanned(item, "expected code = ... or reason = ..."));
        }
    }
    let func =
        func.ok_or_else(|| Error::new_spanned(list, "with(...) needs a function or closure"))?;
    Ok(Check::With {
        func: Box::new(func),
        code,
        reason,
    })
}

struct NvArgs {
    items: Vec<(Ident, Expr)>,
    flags: Vec<Ident>,
}

impl NvArgs {
    fn ensure_allowed(&self, allowed_kv: &[&str], allowed_flags: &[&str], ctx: &str) -> Result<()> {
        for (k, _) in &self.items {
            let ks = k.to_string();
            if !allowed_kv.contains(&ks.as_str()) {
                return Err(Error::new(
                    k.span(),
                    format!("unknown argument `{ks}` in {ctx}"),
                ));
            }
        }
        for f in &self.flags {
            let fs = f.to_string();
            if !allowed_flags.contains(&fs.as_str()) {
                return Err(Error::new(
                    f.span(),
                    format!("unknown flag `{fs}` in {ctx}"),
                ));
            }
        }
        Ok(())
    }

    fn find(&self, key: &str) -> Option<(&Ident, &Expr)> {
        self.items
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(k, e)| (k, e))
    }

    fn str(&self, key: &str) -> Result<Option<String>> {
        let Some((_, expr)) = self.find(key) else {
            return Ok(None);
        };
        lit_str(expr)
            .map(Some)
            .ok_or_else(|| Error::new_spanned(expr, "expected string literal"))
    }

    fn int(&self, key: &str) -> Result<Option<i64>> {
        let Some((_, expr)) = self.find(key) else {
            return Ok(None);
        };
        parse_i64_expr(expr).map(Some)
    }

    fn float(&self, key: &str) -> Result<Option<f64>> {
        let Some((_, expr)) = self.find(key) else {
            return Ok(None);
        };
        parse_f64_expr(expr).map(Some)
    }

    fn usize(&self, key: &str) -> Result<Option<usize>> {
        let Some((_, expr)) = self.find(key) else {
            return Ok(None);
        };
        parse_usize_expr(expr).map(Some)
    }

    fn flag(&self, key: &str) -> Result<bool> {
        if self.flags.iter().any(|f| *f == key) {
            return Ok(true);
        }
        let Some((_, expr)) = self.find(key) else {
            return Ok(false);
        };
        parse_bool_lit(expr)
    }
}

fn parse_nv_list(tokens: &TokenStream) -> Result<NvArgs> {
    let punct = parse_metas(tokens.clone())?;
    let mut items = Vec::new();
    let mut flags = Vec::new();
    for meta in punct {
        match meta {
            Meta::Path(path) => {
                let ident = path
                    .get_ident()
                    .cloned()
                    .ok_or_else(|| Error::new_spanned(&path, "expected identifier flag"))?;
                flags.push(ident);
            }
            Meta::NameValue(nv) => {
                let key = nv
                    .path
                    .get_ident()
                    .cloned()
                    .ok_or_else(|| Error::new_spanned(&nv.path, "expected ident key"))?;
                items.push((key, nv.value));
            }
            other @ Meta::List(_) => {
                return Err(Error::new_spanned(other, "expected name=value or flag"));
            }
        }
    }
    Ok(NvArgs { items, flags })
}

#[allow(clippy::too_many_lines)]
pub(crate) fn parse_constraints(attrs: &[Attribute]) -> Result<Vec<Constraint>> {
    let mut out = Vec::new();
    for attr in attrs {
        if !attr_path_is(attr, "constraint") {
            continue;
        }
        let tokens = attr.meta.require_list()?.tokens.clone();
        let mut expr: Option<Expr> = None;
        let mut async_kind: Option<AsyncConstraintKind> = None;
        let mut code = "CONSTRAINT".to_string();
        let mut field = "body".to_string();
        let mut explicit_field = false;
        let mut reason = "constraint failed".to_string();
        let mut scope: Option<String> = None;
        let mut always = false;

        let punct = parse_exprs(tokens)?;
        for (index, item) in punct.into_iter().enumerate() {
            if index == 0 {
                if let Expr::Assign(assign) = &item {
                    if let Expr::Path(path) = &*assign.left {
                        if path.path.is_ident("code") {
                            code = lit_str(&assign.right).ok_or_else(|| {
                                Error::new_spanned(&assign.right, "expected string literal")
                            })?;
                            continue;
                        }
                    }
                }
                if let Expr::Call(call) = &item {
                    if let Expr::Path(func_path) = &*call.func {
                        if func_path.path.is_ident("async_with") && call.args.len() == 1 {
                            let fn_expr = call.args.first().unwrap().clone();
                            expr = Some(fn_expr.clone());
                            async_kind = Some(AsyncConstraintKind::With(fn_expr));
                            continue;
                        }
                        if func_path.path.is_ident("resolve") && call.args.len() == 1 {
                            let arg = call.args.first().unwrap();
                            let Expr::Path(m_path) = arg else {
                                return Err(Error::new_spanned(
                                    arg,
                                    "resolve(...) expects method or scope::method",
                                ));
                            };
                            match m_path.path.segments.len() {
                                1 => {
                                    let method = m_path.path.segments[0].ident.clone();
                                    expr = Some(arg.clone());
                                    async_kind = Some(AsyncConstraintKind::Resolve(method));
                                    continue;
                                }
                                2 => {
                                    scope = Some(m_path.path.segments[0].ident.to_string());
                                    let method = m_path.path.segments[1].ident.clone();
                                    expr = Some(arg.clone());
                                    async_kind = Some(AsyncConstraintKind::Resolve(method));
                                    continue;
                                }
                                _ => {
                                    return Err(Error::new_spanned(
                                        arg,
                                        "resolve(...) expects method or scope::method",
                                    ));
                                }
                            }
                        }
                    }
                }
                expr = Some(item);
                continue;
            }
            match item {
                Expr::Assign(assign) => {
                    let key = match &*assign.left {
                        Expr::Path(path) => path.path.get_ident().map(ToString::to_string),
                        _ => None,
                    };
                    let Some(key) = key else {
                        return Err(Error::new_spanned(
                            assign.left,
                            "expected code/field/reason/scope/always",
                        ));
                    };
                    match key.as_str() {
                        "code" => {
                            code = lit_str(&assign.right)
                                .ok_or_else(|| Error::new_spanned(&assign.right, "expected string"))?;
                        }
                        "field" => {
                            field = lit_str(&assign.right)
                                .ok_or_else(|| Error::new_spanned(&assign.right, "expected string"))?;
                            explicit_field = true;
                        }
                        "reason" => {
                            reason = lit_str(&assign.right)
                                .ok_or_else(|| Error::new_spanned(&assign.right, "expected string"))?;
                        }
                        "scope" => {
                            scope = Some(
                                lit_str(&assign.right).ok_or_else(|| {
                                    Error::new_spanned(&assign.right, "expected string")
                                })?,
                            );
                        }
                        "always" => {
                            always = parse_bool_lit(&assign.right)?;
                        }
                        other => {
                            return Err(Error::new_spanned(
                                assign,
                                format!("unknown constraint key {other}"),
                            ))
                        }
                    }
                }
                other => {
                    return Err(Error::new_spanned(
                        other,
                        "expected code/field/reason/scope/always assign",
                    ));
                }
            }
        }
        let expr = expr.ok_or_else(|| Error::new(attr.span(), "constraint needs an expression"))?;
        out.push(Constraint {
            expr,
            code,
            field,
            explicit_field,
            reason,
            scope,
            async_kind,
            always,
        });
    }
    Ok(out)
}

pub(crate) fn parse_reply(attrs: &[Attribute]) -> Result<Option<Path>> {
    for attr in attrs {
        if !attr_path_is(attr, "reply") {
            continue;
        }
        match &attr.meta {
            Meta::List(list) => {
                let path: Path = parse2(list.tokens.clone())?;
                return Ok(Some(path));
            }
            other => {
                return Err(Error::new_spanned(
                    other,
                    "#[reply(...)] expects a reply type path, e.g. #[reply(AckView)]",
                ));
            }
        }
    }
    Ok(None)
}

pub(crate) fn reply_short_name(path: &Path) -> String {
    path.segments.last().map_or_else(
        || quote!(#path).to_string().replace(' ', ""),
        |s| s.ident.unraw().to_string(),
    )
}

pub(crate) fn reply_assert_tokens(path: &Path, krate: &Path) -> TokenStream {
    quote! {
        const _: fn() = || {
            fn __assert_reply<T: #krate::Normalize + #krate::Validate + #krate::DescribeModel + #krate::__serde::Serialize>() {}
            __assert_reply::<#path>();
        };
    }
}
