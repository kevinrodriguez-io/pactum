use heck::ToLowerCamelCase;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::{
    parse2, spanned::Spanned, Attribute, Data, DeriveInput, Error, Expr, Fields, Ident, Lit,
    Meta, Result, Type,
};

fn parse_metas(tokens: TokenStream) -> Result<syn::punctuated::Punctuated<Meta, syn::Token![,]>> {
    syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated.parse2(tokens)
}

fn parse_exprs(tokens: TokenStream) -> Result<syn::punctuated::Punctuated<Expr, syn::Token![,]>> {
    syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated.parse2(tokens)
}

fn parse_lit_strs(
    tokens: TokenStream,
) -> Result<syn::punctuated::Punctuated<syn::LitStr, syn::Token![,]>> {
    syn::punctuated::Punctuated::<syn::LitStr, syn::Token![,]>::parse_terminated.parse2(tokens)
}

use crate::attr_path_is;

fn lit_str(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(syn::ExprLit {
            lit: Lit::Str(s), ..
        }) => Some(s.value()),
        _ => None,
    }
}

fn lit_int(expr: &Expr) -> Option<i64> {
    match expr {
        Expr::Lit(syn::ExprLit {
            lit: Lit::Int(i), ..
        }) => i.base10_parse().ok(),
        Expr::Unary(syn::ExprUnary {
            op: syn::UnOp::Neg(_),
            expr,
            ..
        }) => lit_int(expr).map(|v| -v),
        _ => None,
    }
}

fn lit_float(expr: &Expr) -> Option<f64> {
    match expr {
        Expr::Lit(syn::ExprLit {
            lit: Lit::Float(f), ..
        }) => f.base10_parse().ok(),
        Expr::Lit(syn::ExprLit {
            lit: Lit::Int(i), ..
        }) => i.base10_parse::<i64>().ok().map(|v| v as f64),
        _ => None,
    }
}

fn type_name_string(ty: &syn::Type) -> String {
    quote!(#ty).to_string().replace(' ', "")
}

fn is_option(ty: &syn::Type) -> bool {
    matches!(
        ty,
        syn::Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Option")
    )
}

fn field_ident(index: usize, ident: Option<&Ident>) -> Ident {
    ident
        .cloned()
        .unwrap_or_else(|| format_ident!("field_{index}"))
}

pub fn expand(input: DeriveInput) -> Result<TokenStream> {
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let constraints = parse_constraints(&input.attrs)?;

    match &input.data {
        Data::Struct(data) => {
            let fields = named_fields(&data.fields)?;
            let norm = normalize_fields(&fields);
            let validate = validate_fields(&fields, &constraints)?;
            let schema = struct_schema(name, &fields, &constraints)?;
            Ok(quote! {
                impl #impl_generics ::wire_annotations::Normalize for #name #ty_generics #where_clause {
                    fn normalize(&mut self) {
                        #norm
                    }
                }

                impl #impl_generics ::wire_annotations::Validate for #name #ty_generics #where_clause {
                    fn validate_with(
                        &self,
                        ctx: &::wire_annotations::ValidationContext,
                    ) -> ::core::result::Result<(), ::std::vec::Vec<::wire_annotations::FieldViolation>> {
                        let mut __violations = ::std::vec::Vec::new();
                        #validate
                        if __violations.is_empty() {
                            ::core::result::Result::Ok(())
                        } else {
                            ::core::result::Result::Err(__violations)
                        }
                    }
                }

                impl #impl_generics ::wire_annotations::DescribeModel for #name #ty_generics #where_clause {
                    fn model_schema() -> ::wire_annotations::ModelSchema {
                        #schema
                    }
                }
            })
        }
        Data::Enum(data) => {
            let mut norm_arms = Vec::new();
            let mut validate_arms = Vec::new();
            let mut command_specs = Vec::new();
            let mut is_command_enum = false;

            for variant in &data.variants {
                let vname = &variant.ident;
                let fields = named_fields(&variant.fields)?;
                let reply = parse_reply(&variant.attrs)?;
                if reply.is_some() {
                    is_command_enum = true;
                }

                let field_idents: Vec<_> = fields
                    .iter()
                    .enumerate()
                    .map(|(i, f)| field_ident(i, f.ident.as_ref()))
                    .collect();

                let norm_body = normalize_binding_fields(&fields, &field_idents);
                let validate_body = validate_binding_fields(&fields, &field_idents)?;

                if field_idents.is_empty() {
                    norm_arms.push(quote! { Self::#vname => {} });
                    validate_arms.push(quote! { Self::#vname => {} });
                } else {
                    norm_arms.push(quote! {
                        Self::#vname { #(ref mut #field_idents),* } => {
                            #norm_body
                        }
                    });
                    validate_arms.push(quote! {
                        Self::#vname { #(ref #field_idents),* } => {
                            #validate_body
                        }
                    });
                }

                if let Some(reply) = reply {
                    let wire_name = vname.to_string().to_lower_camel_case();
                    let field_schemas = field_schema_tokens(&fields)?;
                    let invariants = field_invariant_tokens(&fields)?;
                    command_specs.push(quote! {
                        ::wire_annotations::CommandSpec {
                            name: #wire_name.to_string(),
                            reply: #reply.to_string(),
                            fields: vec![#(#field_schemas),*],
                            invariants: {
                                let mut __inv = vec![#(#invariants),*];
                                __inv
                            },
                        }
                    });
                }
            }

            let constraint_checks = constraint_tokens(&constraints)?;
            let schema = if is_command_enum {
                quote! {
                    ::wire_annotations::ModelSchema::command_enum(
                        stringify!(#name),
                        vec![#(#command_specs),*],
                    )
                }
            } else {
                quote! {
                    ::wire_annotations::ModelSchema {
                        name: stringify!(#name).to_string(),
                        kind: ::wire_annotations::ModelKind::Enum,
                        fields: ::std::vec::Vec::new(),
                        invariants: ::std::vec::Vec::new(),
                        commands: ::std::vec::Vec::new(),
                    }
                }
            };

            Ok(quote! {
                impl #impl_generics ::wire_annotations::Normalize for #name #ty_generics #where_clause {
                    fn normalize(&mut self) {
                        match self {
                            #(#norm_arms),*
                        }
                    }
                }

                impl #impl_generics ::wire_annotations::Validate for #name #ty_generics #where_clause {
                    fn validate_with(
                        &self,
                        ctx: &::wire_annotations::ValidationContext,
                    ) -> ::core::result::Result<(), ::std::vec::Vec<::wire_annotations::FieldViolation>> {
                        let mut __violations = ::std::vec::Vec::new();
                        match self {
                            #(#validate_arms),*
                        }
                        #constraint_checks
                        if __violations.is_empty() {
                            ::core::result::Result::Ok(())
                        } else {
                            ::core::result::Result::Err(__violations)
                        }
                    }
                }

                impl #impl_generics ::wire_annotations::DescribeModel for #name #ty_generics #where_clause {
                    fn model_schema() -> ::wire_annotations::ModelSchema {
                        #schema
                    }
                }
            })
        }
        Data::Union(_) => Err(Error::new(input.span(), "WireModel does not support unions")),
    }
}

struct FieldInfo {
    ident: Option<Ident>,
    ty: Type,
    norms: Vec<Norm>,
    checks: Vec<Check>,
}

#[derive(Clone)]
enum Norm {
    Trim,
    Lowercase,
    Uppercase,
    StripWhitespace,
    Clamp { min: f64, max: f64 },
}

#[derive(Clone)]
enum Check {
    String {
        min: Option<usize>,
        max: Option<usize>,
        unit: String,
    },
    NonEmpty,
    Ascii,
    Alphanumeric,
    Digits,
    StartsWith(String),
    EndsWith(String),
    OneOf(Vec<String>),
    Email,
    Phone { locale: Option<PhoneLocale> },
    Number {
        min: Option<f64>,
        max: Option<f64>,
        gt: Option<f64>,
        lt: Option<f64>,
        multiple_of: Option<i64>,
    },
    Positive,
    NonNegative,
    Finite,
    DateYmd,
    DateRfc3339,
    TimestampMs {
        min: Option<i64>,
        max: Option<i64>,
        after_now: bool,
        before_now: bool,
    },
    List {
        min: Option<usize>,
        max: Option<usize>,
        unique: bool,
    },
    Nested,
    BoolIsTrue,
    Rule(Ident),
}

#[derive(Clone)]
enum PhoneLocale {
    Static(String),
    Field(Ident),
}

struct Constraint {
    expr: Expr,
    code: String,
    field: String,
    reason: String,
}

fn named_fields(fields: &Fields) -> Result<Vec<FieldInfo>> {
    match fields {
        Fields::Named(named) => named
            .named
            .iter()
            .map(|f| {
                Ok(FieldInfo {
                    ident: f.ident.clone(),
                    ty: f.ty.clone(),
                    norms: parse_norms(&f.attrs)?,
                    checks: parse_checks(&f.attrs)?,
                })
            })
            .collect(),
        Fields::Unit => Ok(Vec::new()),
        Fields::Unnamed(_) => Err(Error::new(
            fields.span(),
            "WireModel requires named fields",
        )),
    }
}

fn parse_norms(attrs: &[Attribute]) -> Result<Vec<Norm>> {
    let mut out = Vec::new();
    for attr in attrs {
        if !attr_path_is(attr, "norm") {
            continue;
        }
        let meta = attr.parse_args_with(syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated)?;
        for item in meta {
            match item {
                Meta::Path(path) if path.is_ident("trim") => out.push(Norm::Trim),
                Meta::Path(path) if path.is_ident("lowercase") => out.push(Norm::Lowercase),
                Meta::Path(path) if path.is_ident("uppercase") => out.push(Norm::Uppercase),
                Meta::Path(path) if path.is_ident("strip_whitespace") => {
                    out.push(Norm::StripWhitespace)
                }
                Meta::List(list) if list.path.is_ident("clamp") => {
                    let args = parse_metas(list.tokens.clone())?;
                    let mut min = None;
                    let mut max = None;
                    for arg in args {
                        if let Meta::NameValue(nv) = arg {
                            if nv.path.is_ident("min") {
                                min = lit_float(&nv.value);
                            } else if nv.path.is_ident("max") {
                                max = lit_float(&nv.value);
                            }
                        }
                    }
                    out.push(Norm::Clamp {
                        min: min.ok_or_else(|| Error::new(list.span(), "clamp needs min"))?,
                        max: max.ok_or_else(|| Error::new(list.span(), "clamp needs max"))?,
                    });
                }
                other => {
                    return Err(Error::new_spanned(other, "unknown norm"));
                }
            }
        }
    }
    Ok(out)
}

fn parse_checks(attrs: &[Attribute]) -> Result<Vec<Check>> {
    let mut out = Vec::new();
    for attr in attrs {
        if !attr_path_is(attr, "check") {
            continue;
        }
        let meta = attr.parse_args_with(syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated)?;
        for item in meta {
            out.push(parse_one_check(item)?);
        }
    }
    Ok(out)
}

fn parse_one_check(meta: Meta) -> Result<Check> {
    match meta {
        Meta::Path(path) if path.is_ident("email") => Ok(Check::Email),
        Meta::Path(path) if path.is_ident("phone") => Ok(Check::Phone { locale: None }),
        Meta::Path(path) if path.is_ident("non_empty") => Ok(Check::NonEmpty),
        Meta::Path(path) if path.is_ident("ascii") => Ok(Check::Ascii),
        Meta::Path(path) if path.is_ident("alphanumeric") => Ok(Check::Alphanumeric),
        Meta::Path(path) if path.is_ident("digits") => Ok(Check::Digits),
        Meta::Path(path) if path.is_ident("positive") => Ok(Check::Positive),
        Meta::Path(path) if path.is_ident("non_negative") => Ok(Check::NonNegative),
        Meta::Path(path) if path.is_ident("finite") => Ok(Check::Finite),
        Meta::Path(path) if path.is_ident("nested") => Ok(Check::Nested),
        Meta::List(list) if list.path.is_ident("string") => {
            let args = parse_nv_list(&list.tokens)?;
            Ok(Check::String {
                min: args.usize("min"),
                max: args.usize("max"),
                unit: args.str("unit").unwrap_or_else(|| "chars".to_string()),
            })
        }
        Meta::List(list) if list.path.is_ident("phone") => {
            let args = parse_nv_list(&list.tokens)?;
            let locale = if let Some(s) = args.str("locale") {
                Some(PhoneLocale::Static(s))
            } else if let Some(ident) = args.path_as_self_field("locale") {
                Some(PhoneLocale::Field(ident))
            } else {
                None
            };
            Ok(Check::Phone { locale })
        }
        Meta::List(list) if list.path.is_ident("number") => {
            let args = parse_nv_list(&list.tokens)?;
            Ok(Check::Number {
                min: args.float("min"),
                max: args.float("max"),
                gt: args.float("gt"),
                lt: args.float("lt"),
                multiple_of: args.int("multiple_of"),
            })
        }
        Meta::List(list) if list.path.is_ident("date") => {
            let inner = list.tokens.to_string();
            if inner.contains("ymd") {
                Ok(Check::DateYmd)
            } else if inner.contains("rfc3339") {
                Ok(Check::DateRfc3339)
            } else {
                Err(Error::new(list.span(), "date expects ymd or rfc3339"))
            }
        }
        Meta::List(list) if list.path.is_ident("timestamp_ms") => {
            let args = parse_nv_list(&list.tokens)?;
            Ok(Check::TimestampMs {
                min: args.int("min"),
                max: args.int("max"),
                after_now: args.flag("after_now"),
                before_now: args.flag("before_now"),
            })
        }
        Meta::List(list) if list.path.is_ident("list") => {
            let args = parse_nv_list(&list.tokens)?;
            Ok(Check::List {
                min: args.usize("min"),
                max: args.usize("max"),
                unique: args.flag("unique"),
            })
        }
        Meta::List(list) if list.path.is_ident("bool") => {
            let inner = list.tokens.to_string();
            if inner.contains("is_true") {
                Ok(Check::BoolIsTrue)
            } else {
                Err(Error::new(list.span(), "bool expects is_true"))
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
            Ok(Check::OneOf(punct.iter().map(|s| s.value()).collect()))
        }
        Meta::NameValue(nv) if nv.path.is_ident("rule") => {
            let Expr::Path(path) = &nv.value else {
                return Err(Error::new_spanned(&nv.value, "rule expects a path"));
            };
            let ident = path
                .path
                .get_ident()
                .cloned()
                .ok_or_else(|| Error::new_spanned(path, "rule expects an ident"))?;
            Ok(Check::Rule(ident))
        }
        other => Err(Error::new_spanned(other, "unknown check")),
    }
}

struct NvArgs {
    items: Vec<(String, Expr)>,
    flags: Vec<String>,
}

impl NvArgs {
    fn str(&self, key: &str) -> Option<String> {
        self.items
            .iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, e)| lit_str(e))
    }
    fn int(&self, key: &str) -> Option<i64> {
        self.items
            .iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, e)| lit_int(e))
    }
    fn float(&self, key: &str) -> Option<f64> {
        self.items
            .iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, e)| lit_float(e))
    }
    fn usize(&self, key: &str) -> Option<usize> {
        self.int(key).map(|v| v as usize)
    }
    fn flag(&self, key: &str) -> bool {
        self.flags.iter().any(|f| f == key)
            || self
                .items
                .iter()
                .any(|(k, e)| {
                    k == key
                        && matches!(
                            e,
                            Expr::Lit(syn::ExprLit {
                                lit: Lit::Bool(b),
                                ..
                            }) if b.value()
                        )
                })
    }
    fn path_as_self_field(&self, key: &str) -> Option<Ident> {
        self.items.iter().find(|(k, _)| k == key).and_then(|(_, e)| {
            if let Expr::Field(f) = e {
                if let Expr::Path(base) = &*f.base {
                    if base.path.is_ident("self") {
                        if let syn::Member::Named(ident) = &f.member {
                            return Some(ident.clone());
                        }
                    }
                }
            }
            None
        })
    }
}

fn parse_nv_list(tokens: &TokenStream) -> Result<NvArgs> {
    let punct = parse_metas(tokens.clone())?;
    let mut items = Vec::new();
    let mut flags = Vec::new();
    for meta in punct {
        match meta {
            Meta::Path(path) => {
                if let Some(ident) = path.get_ident() {
                    flags.push(ident.to_string());
                }
            }
            Meta::NameValue(nv) => {
                let key = nv
                    .path
                    .get_ident()
                    .map(|i| i.to_string())
                    .ok_or_else(|| Error::new_spanned(&nv.path, "expected ident key"))?;
                items.push((key, nv.value));
            }
            other => return Err(Error::new_spanned(other, "expected name=value or flag")),
        }
    }
    Ok(NvArgs { items, flags })
}

fn parse_constraints(attrs: &[Attribute]) -> Result<Vec<Constraint>> {
    let mut out = Vec::new();
    for attr in attrs {
        if !attr_path_is(attr, "constraint") {
            continue;
        }
        // #[constraint(self.a > self.b, code = "...", field = "...", reason = "...")]
        let tokens = attr.meta.require_list()?.tokens.clone();
        let mut expr: Option<Expr> = None;
        let mut code = "CONSTRAINT".to_string();
        let mut field = "body".to_string();
        let mut reason = "constraint failed".to_string();

        // Split on top-level commas carefully by parsing Expr then Meta leftovers is hard.
        // Parse as: first tokens until a top-level `code`/`field`/`reason` name-value.
        let punct = parse_exprs(tokens)?;
        for (index, item) in punct.into_iter().enumerate() {
            if index == 0 {
                // Could be the boolean expr, or already a name=value if written oddly.
                if let Expr::Assign(assign) = &item {
                    if let Expr::Path(path) = &*assign.left {
                        if path.path.is_ident("code") {
                            if let Some(s) = lit_str(&assign.right) {
                                code = s;
                            }
                            continue;
                        }
                    }
                }
                expr = Some(item);
                continue;
            }
            match item {
                Expr::Assign(assign) => {
                    let key = match &*assign.left {
                        Expr::Path(path) => path.path.get_ident().map(|i| i.to_string()),
                        _ => None,
                    };
                    let Some(key) = key else {
                        return Err(Error::new_spanned(assign.left, "expected code/field/reason"));
                    };
                    let value = lit_str(&assign.right)
                        .ok_or_else(|| Error::new_spanned(&assign.right, "expected string"))?;
                    match key.as_str() {
                        "code" => code = value,
                        "field" => field = value,
                        "reason" => reason = value,
                        other => {
                            return Err(Error::new_spanned(
                                assign,
                                format!("unknown constraint key {other}"),
                            ))
                        }
                    }
                }
                other => {
                    return Err(Error::new_spanned(other, "expected code/field/reason assign"));
                }
            }
        }
        let expr = expr.ok_or_else(|| Error::new(attr.span(), "constraint needs an expression"))?;
        out.push(Constraint {
            expr,
            code,
            field,
            reason,
        });
    }
    Ok(out)
}

fn parse_reply(attrs: &[Attribute]) -> Result<Option<String>> {
    for attr in attrs {
        if !attr_path_is(attr, "reply") {
            continue;
        }
        // #[reply(EmojiAck)] or #[wire::reply(EmojiAck)]
        if let Meta::List(list) = &attr.meta {
            let path: syn::Path = parse2(list.tokens.clone())?;
            return Ok(Some(
                path.segments
                    .last()
                    .map(|s| s.ident.to_string())
                    .unwrap_or_else(|| path.to_token_stream_string()),
            ));
        }
        if let Meta::Path(path) = &attr.meta {
            return Ok(Some(
                path.get_ident()
                    .map(|i| i.to_string())
                    .unwrap_or_else(|| quote!(#path).to_string()),
            ));
        }
    }
    Ok(None)
}

trait ToTokenStreamString {
    fn to_token_stream_string(&self) -> String;
}
impl ToTokenStreamString for syn::Path {
    fn to_token_stream_string(&self) -> String {
        quote!(#self).to_string().replace(' ', "")
    }
}

fn normalize_fields(fields: &[FieldInfo]) -> TokenStream {
    let mut stmts = Vec::new();
    for field in fields {
        let Some(ident) = &field.ident else { continue };
        stmts.push(normalize_value(
            quote! { self.#ident },
            &field.ty,
            &field.norms,
            &field.checks,
            false,
        ));
    }
    quote! { #(#stmts)* }
}

fn normalize_binding_fields(fields: &[FieldInfo], idents: &[Ident]) -> TokenStream {
    let mut stmts = Vec::new();
    for (field, ident) in fields.iter().zip(idents) {
        // `ref mut ident` already yields `&mut T`.
        stmts.push(normalize_value(
            quote! { #ident },
            &field.ty,
            &field.norms,
            &field.checks,
            true,
        ));
    }
    quote! { #(#stmts)* }
}

fn normalize_value(
    access: TokenStream,
    ty: &Type,
    norms: &[Norm],
    checks: &[Check],
    already_mut_ref: bool,
) -> TokenStream {
    let mut stmts = Vec::new();
    let is_opt = is_option(ty);
    let mut_place = if already_mut_ref {
        quote! { #access }
    } else {
        quote! { &mut #access }
    };
    for check in checks {
        if let Check::Rule(ident) = check {
            if is_option(ty) {
                stmts.push(quote! {
                    if let Some(ref mut __rule) = #mut_place {
                        let _ = #ident(__rule);
                    }
                });
            } else {
                stmts.push(quote! {
                    let _ = #ident(#mut_place);
                });
            }
        }
    }
    for norm in norms {
        if matches!(norm, Norm::Clamp { .. }) {
            continue;
        }
        let call = match norm {
            Norm::Trim => quote! { ::wire_annotations::trim(__v) },
            Norm::Lowercase => quote! { ::wire_annotations::lowercase(__v) },
            Norm::Uppercase => quote! { ::wire_annotations::uppercase(__v) },
            Norm::StripWhitespace => quote! { ::wire_annotations::strip_whitespace(__v) },
            Norm::Clamp { .. } => unreachable!(),
        };
        if is_opt {
            if already_mut_ref {
                stmts.push(quote! {
                    if let Some(ref mut __v) = *#access {
                        #call;
                    }
                });
            } else {
                stmts.push(quote! {
                    if let Some(ref mut __v) = #access {
                        #call;
                    }
                });
            }
        } else {
            stmts.push(quote! {
                {
                    let __v = #mut_place;
                    #call;
                }
            });
        }
    }
    for norm in norms {
        if let Norm::Clamp { min, max } = norm {
            let min_i = *min as i64;
            let max_i = *max as i64;
            if is_opt {
                if already_mut_ref {
                    stmts.push(quote! {
                        if let Some(ref mut __v) = *#access {
                            ::wire_annotations::clamp_i64(__v, #min_i, #max_i);
                        }
                    });
                } else {
                    stmts.push(quote! {
                        if let Some(ref mut __v) = #access {
                            ::wire_annotations::clamp_i64(__v, #min_i, #max_i);
                        }
                    });
                }
            } else {
                stmts.push(quote! {
                    ::wire_annotations::clamp_i64(#mut_place, #min_i, #max_i);
                });
            }
        }
    }
    if stmts.is_empty() {
        return if already_mut_ref {
            quote! {
                {
                    #[allow(unused_imports)]
                    use ::wire_annotations::Normalize as _;
                    (*#access).normalize();
                }
            }
        } else {
            quote! {
                {
                    #[allow(unused_imports)]
                    use ::wire_annotations::Normalize as _;
                    (#access).normalize();
                }
            }
        };
    }
    quote! { #(#stmts)* }
}

fn validate_fields(fields: &[FieldInfo], constraints: &[Constraint]) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for field in fields {
        let Some(ident) = &field.ident else { continue };
        let name = ident.to_string();
        stmts.push(validate_value(
            quote! { self.#ident },
            &name,
            &field.ty,
            &field.checks,
            Some(quote! { self }),
            false,
        )?);
    }
    let constraint_checks = constraint_tokens(constraints)?;
    Ok(quote! {
        #(#stmts)*
        #constraint_checks
    })
}

fn validate_binding_fields(fields: &[FieldInfo], idents: &[Ident]) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for (field, ident) in fields.iter().zip(idents) {
        let name = ident.to_string();
        stmts.push(validate_value(
            quote! { #ident },
            &name,
            &field.ty,
            &field.checks,
            None,
            true,
        )?);
    }
    Ok(quote! { #(#stmts)* })
}

fn validate_value(
    owned_access: TokenStream,
    field_name: &str,
    ty: &Type,
    checks: &[Check],
    self_access: Option<TokenStream>,
    already_ref: bool,
) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    let is_opt = is_option(ty);
    let place = if already_ref {
        quote! { #owned_access }
    } else {
        quote! { &(#owned_access) }
    };
    for check in checks {
        if is_opt && !matches!(check, Check::Nested) {
            let inner = quote! { __v };
            let check_stmt = check_tokens(check, field_name, &inner, self_access.as_ref())?;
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
            let check_stmt = check_tokens(
                check,
                field_name,
                &quote! { #owned_access },
                self_access.as_ref(),
            )?;
            stmts.push(check_stmt);
        } else {
            let check_stmt = check_tokens(check, field_name, &place, self_access.as_ref())?;
            stmts.push(check_stmt);
        }
    }
    Ok(quote! { #(#stmts)* })
}

fn check_tokens(
    check: &Check,
    field: &str,
    access: &TokenStream,
    self_access: Option<&TokenStream>,
) -> Result<TokenStream> {
    let push = quote! {
        if let ::core::result::Result::Err(__e) = __r {
            __violations.push(__e);
        }
    };
    Ok(match check {
        Check::String { min, max, unit } => {
            let min_t = opt_usize(*min);
            let max_t = opt_usize(*max);
            let unit_t = match unit.as_str() {
                "bytes" => quote! { ::wire_annotations::LengthUnit::Bytes },
                "utf16" => quote! { ::wire_annotations::LengthUnit::Utf16 },
                _ => quote! { ::wire_annotations::LengthUnit::Chars },
            };
            quote! {
                let __r = ::wire_annotations::string_len(#field, #access, #min_t, #max_t, #unit_t);
                #push
            }
        }
        Check::NonEmpty => quote! {
            let __r = ::wire_annotations::non_empty(#field, #access);
            #push
        },
        Check::Ascii => quote! {
            let __r = ::wire_annotations::ascii(#field, #access);
            #push
        },
        Check::Alphanumeric => quote! {
            let __r = ::wire_annotations::alphanumeric(#field, #access);
            #push
        },
        Check::Digits => quote! {
            let __r = ::wire_annotations::digits(#field, #access);
            #push
        },
        Check::StartsWith(prefix) => quote! {
            let __r = ::wire_annotations::starts_with(#field, #access, #prefix);
            #push
        },
        Check::EndsWith(suffix) => quote! {
            let __r = ::wire_annotations::ends_with(#field, #access, #suffix);
            #push
        },
        Check::OneOf(vals) => {
            let lits = vals;
            quote! {
                let __r = ::wire_annotations::one_of(#field, #access, &[#(#lits),*]);
                #push
            }
        }
        Check::Email => quote! {
            let __r = ::wire_annotations::check_email(#field, #access);
            #push
        },
        Check::Phone { locale: None } => quote! {
            let __r = ::wire_annotations::check_phone_e164(#field, #access);
            #push
        },
        Check::Phone {
            locale: Some(PhoneLocale::Static(locale)),
        } => quote! {
            let __r = ::wire_annotations::check_phone_locale(#field, #access, #locale);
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
                let __r = ::wire_annotations::check_phone_locale(#field, #access, &#base.#ident);
                #push
            }
        }
        Check::Number {
            min,
            max,
            gt,
            lt,
            multiple_of,
        } => {
            let min_t = opt_i64(min.map(|v| v as i64));
            let max_t = opt_i64(max.map(|v| v as i64));
            let gt_t = opt_i64(gt.map(|v| v as i64));
            let lt_t = opt_i64(lt.map(|v| v as i64));
            let mult = opt_i64(*multiple_of);
            quote! {
                let __r = ::wire_annotations::number_i64(#field, (*#access) as i64, #min_t, #max_t, #gt_t, #lt_t, #mult);
                #push
            }
        }
        Check::Positive => quote! {
            let __r = ::wire_annotations::positive_i64(#field, (*#access) as i64);
            #push
        },
        Check::NonNegative => quote! {
            let __r = ::wire_annotations::non_negative_i64(#field, (*#access) as i64);
            #push
        },
        Check::Finite => quote! {
            let __r = ::wire_annotations::finite_f64(#field, *#access);
            #push
        },
        Check::DateYmd => quote! {
            let __r = ::wire_annotations::check_ymd(#field, #access).map(|_| ());
            #push
        },
        Check::DateRfc3339 => quote! {
            let __r = ::wire_annotations::check_rfc3339(#field, #access);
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
                let __r = ::wire_annotations::timestamp_ms(
                    #field, *#access, #min_t, #max_t, #after_now, #before_now, ctx,
                );
                #push
            }
        }
        Check::List { min, max, unique } => {
            let min_t = opt_usize(*min);
            let max_t = opt_usize(*max);
            let unique_check = if *unique {
                quote! {
                    let __r = ::wire_annotations::list_unique_strings(#field, #access);
                    #push
                }
            } else {
                quote! {}
            };
            quote! {
                let __r = ::wire_annotations::list_len(#field, #access, #min_t, #max_t);
                #push
                #unique_check
            }
        }
        Check::Nested => quote! {
            {
                #[allow(unused_imports)]
                use ::wire_annotations::Validate as _;
                if let ::core::result::Result::Err(__inner) = (#access).validate_with(ctx) {
                    __violations.extend(::wire_annotations::prefix_nested(#field, __inner));
                }
            }
        },
        Check::BoolIsTrue => quote! {
            let __r = ::wire_annotations::bool_is_true(#field, *#access);
            #push
        },
        Check::Rule(ident) => {
            let spec_fn = format_ident!("{ident}_rule_spec");
            quote! {
                {
                    let mut __tmp = (#access).clone();
                    match #ident(&mut __tmp) {
                        ::core::result::Result::Ok(()) => {}
                        ::core::result::Result::Err(__msg) => {
                            __violations.push(::wire_annotations::FieldViolation::new(
                                #field,
                                #spec_fn().code,
                                __msg,
                            ));
                        }
                    }
                }
            }
        },
    })
}

fn constraint_tokens(constraints: &[Constraint]) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for c in constraints {
        let expr = &c.expr;
        let code = &c.code;
        let field = &c.field;
        let reason = &c.reason;
        stmts.push(quote! {
            if !(#expr) {
                __violations.push(::wire_annotations::constraint_violation(#field, #code, #reason));
            }
        });
    }
    Ok(quote! { #(#stmts)* })
}

fn struct_schema(
    name: &Ident,
    fields: &[FieldInfo],
    constraints: &[Constraint],
) -> Result<TokenStream> {
    let field_schemas = field_schema_tokens(fields)?;
    let field_invariants = field_invariant_tokens(fields)?;
    let constraint_specs: Vec<_> = constraints
        .iter()
        .map(|c| {
            let code = &c.code;
            let field = &c.field;
            let expr = &c.expr;
            let detail = quote!(#expr).to_string();
            quote! {
                ::wire_annotations::InvariantSpec {
                    code: #code.to_string(),
                    field: ::core::option::Option::Some(#field.to_string()),
                    kind: "constraint".to_string(),
                    detail: #detail.to_string(),
                }
            }
        })
        .collect();
    Ok(quote! {
        {
            let mut __fields = vec![#(#field_schemas),*];
            let mut __invariants = vec![#(#field_invariants),*];
            __invariants.extend([#(#constraint_specs),*]);
            ::wire_annotations::ModelSchema {
                name: stringify!(#name).to_string(),
                kind: ::wire_annotations::ModelKind::Struct,
                fields: __fields,
                invariants: __invariants,
                commands: ::std::vec::Vec::new(),
            }
        }
    })
}

fn field_schema_tokens(fields: &[FieldInfo]) -> Result<Vec<TokenStream>> {
    let mut out = Vec::new();
    for field in fields {
        let Some(ident) = &field.ident else { continue };
        let name = ident.to_string();
        let type_name = type_name_string(&field.ty);
        let optional = is_option(&field.ty);
        let norms: Vec<_> = field
            .norms
            .iter()
            .map(|n| match n {
                Norm::Trim => "trim",
                Norm::Lowercase => "lowercase",
                Norm::Uppercase => "uppercase",
                Norm::StripWhitespace => "strip_whitespace",
                Norm::Clamp { .. } => "clamp",
            })
            .collect();
        let invariants = checks_to_specs(&name, &field.checks);
        out.push(quote! {
            ::wire_annotations::FieldSchema {
                name: #name.to_string(),
                type_name: #type_name.to_string(),
                optional: #optional,
                normalizers: vec![#(#norms.to_string()),*],
                invariants: vec![#(#invariants),*],
            }
        });
    }
    Ok(out)
}

fn field_invariant_tokens(fields: &[FieldInfo]) -> Result<Vec<TokenStream>> {
    let mut out = Vec::new();
    for field in fields {
        let Some(ident) = &field.ident else { continue };
        let name = ident.to_string();
        out.extend(checks_to_specs(&name, &field.checks));
    }
    Ok(out)
}

fn checks_to_specs(field: &str, checks: &[Check]) -> Vec<TokenStream> {
    checks
        .iter()
        .map(|check| {
            let (code, kind, detail) = match check {
                Check::String { min, max, unit } => (
                    "STRING_LEN",
                    "string",
                    format!("min={min:?} max={max:?} unit={unit}"),
                ),
                Check::NonEmpty => ("STRING_EMPTY", "non_empty", "non_empty".into()),
                Check::Ascii => ("STRING_NOT_ASCII", "ascii", "ascii".into()),
                Check::Alphanumeric => (
                    "STRING_NOT_ALPHANUMERIC",
                    "alphanumeric",
                    "alphanumeric".into(),
                ),
                Check::Digits => ("STRING_NOT_DIGITS", "digits", "digits".into()),
                Check::StartsWith(p) => ("STRING_PREFIX", "starts_with", p.clone()),
                Check::EndsWith(s) => ("STRING_SUFFIX", "ends_with", s.clone()),
                Check::OneOf(v) => ("STRING_ONE_OF", "one_of", format!("{v:?}")),
                Check::Email => ("INVALID_EMAIL", "email", "email".into()),
                Check::Phone { locale } => (
                    "INVALID_PHONE",
                    "phone",
                    match locale {
                        None => "e164".into(),
                        Some(PhoneLocale::Static(s)) => format!("locale={s}"),
                        Some(PhoneLocale::Field(i)) => format!("locale=self.{i}"),
                    },
                ),
                Check::Number { .. } => ("NUMBER", "number", "number".into()),
                Check::Positive => ("NUMBER_NOT_POSITIVE", "positive", "positive".into()),
                Check::NonNegative => ("NUMBER_NEGATIVE", "non_negative", "non_negative".into()),
                Check::Finite => ("NUMBER_NOT_FINITE", "finite", "finite".into()),
                Check::DateYmd => ("INVALID_DATE", "date", "ymd".into()),
                Check::DateRfc3339 => ("INVALID_DATE", "date", "rfc3339".into()),
                Check::TimestampMs { .. } => ("TIMESTAMP", "timestamp_ms", "timestamp_ms".into()),
                Check::List { min, max, unique } => (
                    "LIST",
                    "list",
                    format!("min={min:?} max={max:?} unique={unique}"),
                ),
                Check::Nested => ("NESTED", "nested", "nested".into()),
                Check::BoolIsTrue => ("BOOL_NOT_TRUE", "bool", "is_true".into()),
                Check::Rule(id) => ("CUSTOM_RULE", "rule", id.to_string()),
            };
            quote! {
                ::wire_annotations::InvariantSpec {
                    code: #code.to_string(),
                    field: ::core::option::Option::Some(#field.to_string()),
                    kind: #kind.to_string(),
                    detail: #detail.to_string(),
                }
            }
        })
        .collect()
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

