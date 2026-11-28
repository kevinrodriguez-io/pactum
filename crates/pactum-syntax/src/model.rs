use heck::{
    ToKebabCase, ToLowerCamelCase, ToShoutyKebabCase, ToShoutySnakeCase, ToSnakeCase,
    ToUpperCamelCase,
};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::{
    parse2, spanned::Spanned, Attribute, Data, DeriveInput, Error, Expr, Fields, Ident, Lit, Meta,
    Path, Result, Type,
};

pub(crate) fn attr_path_is(attr: &Attribute, name: &str) -> bool {
    attr.path()
        .segments
        .last()
        .is_some_and(|seg| seg.ident == name)
}

pub(crate) fn parse_metas(
    tokens: TokenStream,
) -> Result<syn::punctuated::Punctuated<Meta, syn::Token![,]>> {
    syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated.parse2(tokens)
}

fn parse_exprs(
    tokens: TokenStream,
) -> Result<syn::punctuated::Punctuated<Expr, syn::Token![,]>> {
    syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated.parse2(tokens)
}

fn parse_lit_strs(
    tokens: TokenStream,
) -> Result<syn::punctuated::Punctuated<syn::LitStr, syn::Token![,]>> {
    syn::punctuated::Punctuated::<syn::LitStr, syn::Token![,]>::parse_terminated.parse2(tokens)
}

pub(crate) fn resolve_crate_path(attrs: &[Attribute], default_crate: &str) -> Result<Path> {
    for attr in attrs {
        if !attr_path_is(attr, "pactum") && !attr_path_is(attr, "wire") {
            continue;
        }
        let metas = attr.parse_args_with(
            syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated,
        )?;
        for meta in metas {
            if let Meta::NameValue(nv) = meta {
                if nv.path.is_ident("crate") {
                    if let Some(s) = lit_str(&nv.value) {
                        return syn::parse_str::<Path>(&s);
                    }
                    if let Expr::Path(p) = nv.value {
                        return Ok(p.path);
                    }
                    return Err(Error::new_spanned(
                        nv.value,
                        "expected crate path string or path",
                    ));
                }
            }
        }
    }
    syn::parse_str::<Path>(default_crate)
}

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
        Expr::Unary(syn::ExprUnary {
            op: syn::UnOp::Neg(_),
            expr,
            ..
        }) => lit_float(expr).map(|v| -v),
        _ => None,
    }
}

fn type_name_string(ty: &syn::Type) -> String {
    quote!(#ty).to_string().replace(' ', "")
}

pub(crate) fn is_option(ty: &syn::Type) -> bool {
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

#[derive(Clone, Copy, Default)]
enum RenameRule {
    #[default]
    None,
    LowerCase,
    UpperCase,
    PascalCase,
    CamelCase,
    SnakeCase,
    ScreamingSnakeCase,
    KebabCase,
    ScreamingKebabCase,
}

impl RenameRule {
    fn from_str(s: &str) -> Option<Self> {
        match s {
            "lowercase" => Some(Self::LowerCase),
            "UPPERCASE" => Some(Self::UpperCase),
            "PascalCase" => Some(Self::PascalCase),
            "camelCase" => Some(Self::CamelCase),
            "snake_case" => Some(Self::SnakeCase),
            "SCREAMING_SNAKE_CASE" => Some(Self::ScreamingSnakeCase),
            "kebab-case" => Some(Self::KebabCase),
            "SCREAMING-KEBAB-CASE" => Some(Self::ScreamingKebabCase),
            _ => None,
        }
    }

    fn apply_field(self, ident: &str) -> String {
        match self {
            Self::None => ident.to_string(),
            Self::LowerCase => ident.to_ascii_lowercase(),
            Self::UpperCase => ident.to_ascii_uppercase(),
            Self::PascalCase => ident.to_upper_camel_case(),
            Self::CamelCase => ident.to_lower_camel_case(),
            Self::SnakeCase => ident.to_snake_case(),
            Self::ScreamingSnakeCase => ident.to_shouty_snake_case(),
            Self::KebabCase => ident.to_kebab_case(),
            Self::ScreamingKebabCase => ident.to_shouty_kebab_case(),
        }
    }

    fn apply_variant(self, ident: &str) -> String {
        self.apply_field(ident)
    }
}

#[derive(Default)]
struct SerdeAttrs {
    rename: Option<String>,
    rename_all: RenameRule,
    tag: Option<String>,
}

fn parse_serde_attrs(attrs: &[Attribute]) -> SerdeAttrs {
    let mut out = SerdeAttrs::default();
    for attr in attrs {
        if !attr_path_is(attr, "serde") {
            continue;
        }
        let Ok(metas) = attr.parse_args_with(
            syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated,
        ) else {
            continue;
        };
        for meta in metas {
            if let Meta::NameValue(nv) = meta {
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
                } else if nv.path.is_ident("tag") {
                    if let Some(s) = lit_str(&nv.value) {
                        out.tag = Some(s);
                    }
                }
            }
        }
    }
    out
}

pub fn expand(input: DeriveInput, default_crate: &str) -> Result<TokenStream> {
    let krate = resolve_crate_path(&input.attrs, default_crate)?;
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let constraints = parse_constraints(&input.attrs)?;
    let container_serde = parse_serde_attrs(&input.attrs);

    match &input.data {
        Data::Struct(data) => {
            let fields = collect_fields(&data.fields, container_serde.rename_all)?;
            let norm = normalize_fields(&fields, &krate);
            let validate = validate_fields(&fields, &constraints, &krate)?;
            let schema = struct_schema(name, &fields, &constraints, &krate)?;
            Ok(quote! {
                impl #impl_generics #krate::Normalize for #name #ty_generics #where_clause {
                    fn normalize(&mut self) {
                        #norm
                    }
                }

                impl #impl_generics #krate::Validate for #name #ty_generics #where_clause {
                    fn validate_with(
                        &self,
                        ctx: &#krate::ValidationContext,
                    ) -> ::core::result::Result<(), ::std::vec::Vec<#krate::FieldIssue>> {
                        let mut __issues = ::std::vec::Vec::new();
                        #validate
                        if __issues.is_empty() {
                            ::core::result::Result::Ok(())
                        } else {
                            ::core::result::Result::Err(__issues)
                        }
                    }
                }

                impl #impl_generics #krate::DescribeModel for #name #ty_generics #where_clause {
                    fn model_schema() -> #krate::ModelSchema {
                        #schema
                    }
                }
            })
        }
        Data::Enum(data) => {
            let mut norm_arms = Vec::new();
            let mut validate_arms = Vec::new();
            let mut command_specs = Vec::new();
            let mut variant_schemas = Vec::new();
            let mut reply_assertions = Vec::new();
            let mut is_command_enum = false;

            for variant in &data.variants {
                let vname = &variant.ident;
                let variant_serde = parse_serde_attrs(&variant.attrs);
                let wire_vname = variant_serde
                    .rename
                    .unwrap_or_else(|| container_serde.rename_all.apply_variant(&vname.to_string()));
                let reply = parse_reply(&variant.attrs)?;
                if reply.is_some() {
                    is_command_enum = true;
                }
                let variant_constraints = parse_constraints(&variant.attrs)?;

                match &variant.fields {
                    Fields::Unit => {
                        norm_arms.push(quote! { Self::#vname => {} });
                        let vconstraint_checks =
                            variant_constraint_tokens(&variant_constraints, &krate)?;
                        validate_arms.push(quote! { Self::#vname => { #vconstraint_checks } });
                        if let Some(reply_path) = reply {
                            let reply_name = reply_short_name(&reply_path);
                            reply_assertions.push(reply_assert_tokens(&reply_path, &krate));
                            command_specs.push(quote! {
                                #krate::CommandSpec {
                                    name: #wire_vname.to_string(),
                                    reply: #reply_name.to_string(),
                                    fields: ::std::vec::Vec::new(),
                                    invariants: ::std::vec::Vec::new(),
                                }
                            });
                        } else {
                            variant_schemas.push(quote! {
                                #krate::VariantSchema {
                                    name: #wire_vname.to_string(),
                                    fields: ::std::vec::Vec::new(),
                                    invariants: ::std::vec::Vec::new(),
                                }
                            });
                        }
                    }
                    Fields::Named(_) => {
                        let fields = collect_fields(&variant.fields, variant_serde.rename_all)?;
                        let field_idents: Vec<_> = fields
                            .iter()
                            .enumerate()
                            .map(|(i, f)| field_ident(i, f.ident.as_ref()))
                            .collect();

                        let norm_body = normalize_binding_fields(&fields, &field_idents, &krate);
                        let validate_body = validate_binding_fields(&fields, &field_idents, &krate)?;
                        let vconstraint_checks =
                            variant_constraint_tokens(&variant_constraints, &krate)?;

                        norm_arms.push(quote! {
                            Self::#vname { #(ref mut #field_idents),* } => {
                                #norm_body
                            }
                        });
                        validate_arms.push(quote! {
                            Self::#vname { #(ref #field_idents),* } => {
                                #validate_body
                                #vconstraint_checks
                            }
                        });

                        let field_schemas = field_schema_tokens(&fields, &krate)?;
                        let mut invariants = field_invariant_tokens(&fields, &krate)?;
                        invariants.extend(constraint_spec_tokens(&variant_constraints, &krate));

                        if let Some(reply_path) = reply {
                            let reply_name = reply_short_name(&reply_path);
                            reply_assertions.push(reply_assert_tokens(&reply_path, &krate));
                            command_specs.push(quote! {
                                #krate::CommandSpec {
                                    name: #wire_vname.to_string(),
                                    reply: #reply_name.to_string(),
                                    fields: vec![#(#field_schemas),*],
                                    invariants: {
                                        let mut __inv: ::std::vec::Vec<#krate::InvariantSpec> = ::std::vec::Vec::new();
                                        #(#invariants)*
                                        __inv
                                    },
                                }
                            });
                        } else {
                            variant_schemas.push(quote! {
                                #krate::VariantSchema {
                                    name: #wire_vname.to_string(),
                                    fields: vec![#(#field_schemas),*],
                                    invariants: {
                                        let mut __inv: ::std::vec::Vec<#krate::InvariantSpec> = ::std::vec::Vec::new();
                                        #(#invariants)*
                                        __inv
                                    },
                                }
                            });
                        }
                    }
                    Fields::Unnamed(unnamed) => {
                        let fields = collect_unnamed_fields(unnamed)?;
                        let field_idents: Vec<_> = (0..fields.len())
                            .map(|i| format_ident!("__f{i}"))
                            .collect();
                        let norm_body = normalize_binding_fields(&fields, &field_idents, &krate);
                        let validate_body =
                            validate_binding_fields(&fields, &field_idents, &krate)?;
                        norm_arms.push(quote! {
                            Self::#vname(#(ref mut #field_idents),*) => {
                                #norm_body
                            }
                        });
                        validate_arms.push(quote! {
                            Self::#vname(#(ref #field_idents),*) => {
                                #validate_body
                            }
                        });
                        let field_schemas = field_schema_tokens(&fields, &krate)?;
                        let invariants = field_invariant_tokens(&fields, &krate)?;
                        if let Some(reply_path) = reply {
                            let reply_name = reply_short_name(&reply_path);
                            reply_assertions.push(reply_assert_tokens(&reply_path, &krate));
                            command_specs.push(quote! {
                                #krate::CommandSpec {
                                    name: #wire_vname.to_string(),
                                    reply: #reply_name.to_string(),
                                    fields: vec![#(#field_schemas),*],
                                    invariants: {
                                        let mut __inv: ::std::vec::Vec<#krate::InvariantSpec> = ::std::vec::Vec::new();
                                        #(#invariants)*
                                        __inv
                                    },
                                }
                            });
                        } else {
                            variant_schemas.push(quote! {
                                #krate::VariantSchema {
                                    name: #wire_vname.to_string(),
                                    fields: vec![#(#field_schemas),*],
                                    invariants: {
                                        let mut __inv: ::std::vec::Vec<#krate::InvariantSpec> = ::std::vec::Vec::new();
                                        #(#invariants)*
                                        __inv
                                    },
                                }
                            });
                        }
                    }
                }
            }

            let constraint_checks = constraint_tokens(&constraints, &krate)?;
            let enum_constraint_specs = constraint_spec_tokens(&constraints, &krate);
            let tag_expr = match &container_serde.tag {
                Some(t) => quote! { ::core::option::Option::Some(#t.to_string()) },
                None => quote! { ::core::option::Option::None },
            };
            let schema = if is_command_enum {
                quote! {
                    {
                        let mut __schema = #krate::ModelSchema::command_enum(
                            stringify!(#name),
                            vec![#(#command_specs),*],
                        );
                        __schema.tag = #tag_expr;
                        let mut __inv: ::std::vec::Vec<#krate::InvariantSpec> = ::std::vec::Vec::new();
                        #(#enum_constraint_specs)*
                        __schema.invariants.extend(__inv);
                        __schema
                    }
                }
            } else {
                quote! {
                    {
                        let __variants = vec![#(#variant_schemas),*];
                        let mut __inv: ::std::vec::Vec<#krate::InvariantSpec> = __variants
                            .iter()
                            .flat_map(|v| v.invariants.iter().cloned())
                            .collect();
                        #(#enum_constraint_specs)*
                        #krate::ModelSchema {
                            name: stringify!(#name).to_string(),
                            kind: #krate::ModelKind::Enum,
                            tag: #tag_expr,
                            fields: ::std::vec::Vec::new(),
                            invariants: __inv,
                            variants: __variants,
                            commands: ::std::vec::Vec::new(),
                        }
                    }
                }
            };

            Ok(quote! {
                #(#reply_assertions)*

                impl #impl_generics #krate::Normalize for #name #ty_generics #where_clause {
                    fn normalize(&mut self) {
                        match self {
                            #(#norm_arms),*
                        }
                    }
                }

                impl #impl_generics #krate::Validate for #name #ty_generics #where_clause {
                    fn validate_with(
                        &self,
                        ctx: &#krate::ValidationContext,
                    ) -> ::core::result::Result<(), ::std::vec::Vec<#krate::FieldIssue>> {
                        let mut __issues = ::std::vec::Vec::new();
                        match self {
                            #(#validate_arms),*
                        }
                        #constraint_checks
                        if __issues.is_empty() {
                            ::core::result::Result::Ok(())
                        } else {
                            ::core::result::Result::Err(__issues)
                        }
                    }
                }

                impl #impl_generics #krate::DescribeModel for #name #ty_generics #where_clause {
                    fn model_schema() -> #krate::ModelSchema {
                        #schema
                    }
                }
            })
        }
        Data::Union(_) => Err(Error::new(input.span(), "Model does not support unions")),
    }
}

pub(crate) struct FieldInfo {
    pub ident: Option<Ident>,
    pub wire_name: String,
    pub ty: Type,
    pub norms: Vec<Norm>,
    pub checks: Vec<Check>,
}

#[derive(Clone)]
pub(crate) enum Norm {
    Trim,
    Lowercase,
    Uppercase,
    StripWhitespace,
    Clamp { min: f64, max: f64 },
    With(Box<Expr>),
    Rule(Path),
}

#[derive(Clone)]
pub(crate) enum Check {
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
    Uuid,
    Url { require_https: bool },
    Slug,
    Charset(String),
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
    Each {
        norms: Vec<Norm>,
        checks: Vec<Check>,
    },
    Keys {
        checks: Vec<Check>,
    },
    Values {
        norms: Vec<Norm>,
        checks: Vec<Check>,
    },
    Any(Vec<Check>),
    Not(Box<Check>),
    Nested,
    BoolIsTrue,
    Rule(Path),
    With {
        func: Box<Expr>,
        code: String,
        reason: String,
    },
}

#[derive(Clone)]
pub(crate) enum PhoneLocale {
    Static(String),
    Field(Ident),
}

struct Constraint {
    expr: Expr,
    code: String,
    field: String,
    reason: String,
}

fn collect_fields(fields: &Fields, container_rename: RenameRule) -> Result<Vec<FieldInfo>> {
    match fields {
        Fields::Named(named) => named
            .named
            .iter()
            .map(|f| {
                let ident = f.ident.clone();
                let rust_name = ident.as_ref().map(|i| i.to_string()).unwrap_or_default();
                let f_serde = parse_serde_attrs(&f.attrs);
                let wire_name = f_serde
                    .rename
                    .unwrap_or_else(|| container_rename.apply_field(&rust_name));
                Ok(FieldInfo {
                    ident,
                    wire_name,
                    ty: f.ty.clone(),
                    norms: parse_norms(&f.attrs)?,
                    checks: parse_checks(&f.attrs)?,
                })
            })
            .collect(),
        Fields::Unit => Ok(Vec::new()),
        Fields::Unnamed(_) => Err(Error::new(
            fields.span(),
            "Model requires named fields",
        )),
    }
}

fn collect_unnamed_fields(fields: &syn::FieldsUnnamed) -> Result<Vec<FieldInfo>> {
    fields
        .unnamed
        .iter()
        .enumerate()
        .map(|(i, f)| {
            Ok(FieldInfo {
                ident: None,
                wire_name: format!("field_{i}"),
                ty: f.ty.clone(),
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
            Ok(Norm::Clamp {
                min: min.ok_or_else(|| Error::new(list.span(), "clamp needs min"))?,
                max: max.ok_or_else(|| Error::new(list.span(), "clamp needs max"))?,
            })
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
            } else {
                args.path_as_self_field("locale").map(PhoneLocale::Field)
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
        Meta::List(list) if list.path.is_ident("each") => {
            let (norms, checks) = parse_pipeline_items(&list.tokens)?;
            Ok(Check::Each { norms, checks })
        }
        Meta::List(list) if list.path.is_ident("keys") => {
            let (norms, checks) = parse_pipeline_items(&list.tokens)?;
            if !norms.is_empty() {
                return Err(Error::new(list.span(), "keys(...) cannot contain norm(...)"));
            }
            Ok(Check::Keys { checks })
        }
        Meta::List(list) if list.path.is_ident("values") => {
            let (norms, checks) = parse_pipeline_items(&list.tokens)?;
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
            Ok(Check::Any(branches))
        }
        Meta::List(list) if list.path.is_ident("not") => {
            let inner: Meta = parse2(list.tokens.clone())?;
            Ok(Check::Not(Box::new(parse_one_check(inner)?)))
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
        other => Err(Error::new_spanned(other, "unknown check")),
    }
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
                Expr::Path(p) => p.path.get_ident().map(|i| i.to_string()),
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
    let func = func.ok_or_else(|| Error::new_spanned(list, "with(...) needs a function or closure"))?;
    Ok(Check::With {
        func: Box::new(func),
        code,
        reason,
    })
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
            || self.items.iter().any(|(k, e)| {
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
        let tokens = attr.meta.require_list()?.tokens.clone();
        let mut expr: Option<Expr> = None;
        let mut code = "CONSTRAINT".to_string();
        let mut field = "body".to_string();
        let mut reason = "constraint failed".to_string();

        let punct = parse_exprs(tokens)?;
        for (index, item) in punct.into_iter().enumerate() {
            if index == 0 {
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

fn parse_reply(attrs: &[Attribute]) -> Result<Option<Path>> {
    for attr in attrs {
        if !attr_path_is(attr, "reply") {
            continue;
        }
        if let Meta::List(list) = &attr.meta {
            let path: Path = parse2(list.tokens.clone())?;
            return Ok(Some(path));
        }
        if let Meta::Path(path) = &attr.meta {
            return Ok(Some(path.clone()));
        }
    }
    Ok(None)
}

fn reply_short_name(path: &Path) -> String {
    path.segments
        .last()
        .map(|s| s.ident.to_string())
        .unwrap_or_else(|| quote!(#path).to_string().replace(' ', ""))
}

fn reply_assert_tokens(path: &Path, krate: &Path) -> TokenStream {
    quote! {
        const _: fn() = || {
            fn __assert_reply<T: #krate::Normalize + #krate::Validate + #krate::DescribeModel + ::serde::Serialize>() {}
            __assert_reply::<#path>();
        };
    }
}

pub(crate) fn companion_path(path: &Path, suffix: &str) -> Path {
    let mut out = path.clone();
    if let Some(last) = out.segments.last_mut() {
        last.ident = format_ident!("{}_{}", last.ident, suffix);
    }
    out
}

fn normalize_fields(fields: &[FieldInfo], krate: &Path) -> TokenStream {
    let mut stmts = Vec::new();
    for field in fields {
        let Some(ident) = &field.ident else { continue };
        stmts.push(normalize_value(
            quote! { self.#ident },
            is_option(&field.ty),
            &field.norms,
            &field.checks,
            false,
            krate,
        ));
    }
    quote! { #(#stmts)* }
}

fn normalize_binding_fields(fields: &[FieldInfo], idents: &[Ident], krate: &Path) -> TokenStream {
    let mut stmts = Vec::new();
    for (field, ident) in fields.iter().zip(idents) {
        stmts.push(normalize_value(
            quote! { #ident },
            is_option(&field.ty),
            &field.norms,
            &field.checks,
            true,
            krate,
        ));
    }
    quote! { #(#stmts)* }
}

pub(crate) fn normalize_value(
    access: TokenStream,
    is_opt: bool,
    norms: &[Norm],
    checks: &[Check],
    already_mut_ref: bool,
    krate: &Path,
) -> TokenStream {
    let mut stmts = Vec::new();
    let mut_place = if already_mut_ref {
        quote! { #access }
    } else {
        quote! { &mut #access }
    };

    // 1. Run #[norm(...)] first (non-clamp, clamp, with, norm(rule = ...))
    for norm in norms {
        let stmt = norm_one_stmt(norm, &access, &mut_place, is_opt, already_mut_ref, krate);
        stmts.push(stmt);
    }

    // 2. Run rule normalizers referenced from #[check(rule = ...)]
    for check in checks {
        if let Check::Rule(path) = check {
            let norm_fn = companion_path(path, "pactum_norm");
            if is_opt {
                let inner = if already_mut_ref {
                    quote! { *#access }
                } else {
                    quote! { #access }
                };
                stmts.push(quote! {
                    if let Some(ref mut __rule) = #inner {
                        #norm_fn(__rule);
                    }
                });
            } else {
                stmts.push(quote! {
                    #norm_fn(&mut *#mut_place);
                });
            }
        }
    }

    // 3. Run element/value normalizers inside each(...) and values(...)
    for check in checks {
        match check {
            Check::Each {
                norms: elem_norms,
                checks: elem_checks,
            } => {
                let elem_body = normalize_value(
                    quote! { __elem },
                    false,
                    elem_norms,
                    elem_checks,
                    true,
                    krate,
                );
                if !elem_body.is_empty() {
                    if is_opt {
                        let inner = if already_mut_ref {
                            quote! { *#access }
                        } else {
                            quote! { #access }
                        };
                        stmts.push(quote! {
                            if let Some(ref mut __list) = #inner {
                                for __elem in __list.iter_mut() {
                                    #elem_body
                                }
                            }
                        });
                    } else {
                        stmts.push(quote! {
                            for __elem in (#mut_place).iter_mut() {
                                #elem_body
                            }
                        });
                    }
                }
            }
            Check::Values {
                norms: val_norms,
                checks: val_checks,
            } => {
                let val_body = normalize_value(
                    quote! { __val },
                    false,
                    val_norms,
                    val_checks,
                    true,
                    krate,
                );
                if !val_body.is_empty() {
                    if is_opt {
                        let inner = if already_mut_ref {
                            quote! { *#access }
                        } else {
                            quote! { #access }
                        };
                        stmts.push(quote! {
                            if let Some(ref mut __map) = #inner {
                                for (_, __val) in __map.iter_mut() {
                                    #val_body
                                }
                            }
                        });
                    } else {
                        stmts.push(quote! {
                            for (_, __val) in (#mut_place).iter_mut() {
                                #val_body
                            }
                        });
                    }
                }
            }
            _ => {}
        }
    }

    // 4. Recurse into nested models
    let has_nested = checks.iter().any(|c| matches!(c, Check::Nested));
    if has_nested || stmts.is_empty() {
        let target = if already_mut_ref {
            quote! { (*#access) }
        } else {
            quote! { (#access) }
        };
        stmts.push(quote! {
            {
                #[allow(unused_imports)]
                use #krate::Normalize as _;
                #target.normalize();
            }
        });
    }

    quote! { #(#stmts)* }
}

fn norm_one_stmt(
    norm: &Norm,
    access: &TokenStream,
    mut_place: &TokenStream,
    is_opt: bool,
    already_mut_ref: bool,
    krate: &Path,
) -> TokenStream {
    let call_on_v = match norm {
        Norm::Trim => quote! { #krate::trim(__v); },
        Norm::Lowercase => quote! { #krate::lowercase(__v); },
        Norm::Uppercase => quote! { #krate::uppercase(__v); },
        Norm::StripWhitespace => quote! { #krate::strip_whitespace(__v); },
        Norm::Clamp { min, max } => quote! { #krate::ClampNum::clamp_in_place(__v, #min, #max); },
        Norm::With(expr) => quote! { (#expr)(__v); },
        Norm::Rule(path) => {
            let norm_fn = companion_path(path, "pactum_norm");
            quote! { #norm_fn(__v); }
        }
    };
    if is_opt {
        let inner = if already_mut_ref {
            quote! { *#access }
        } else {
            quote! { #access }
        };
        quote! {
            if let Some(ref mut __v) = #inner {
                #call_on_v
            }
        }
    } else {
        quote! {
            {
                let __v = &mut *#mut_place;
                #call_on_v
            }
        }
    }
}

fn validate_fields(fields: &[FieldInfo], constraints: &[Constraint], krate: &Path) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for field in fields {
        let Some(ident) = &field.ident else { continue };
        stmts.push(validate_value(
            quote! { self.#ident },
            &field.wire_name,
            is_option(&field.ty),
            &field.checks,
            Some(quote! { self }),
            false,
            krate,
        )?);
    }
    let constraint_checks = constraint_tokens(constraints, krate)?;
    Ok(quote! {
        #(#stmts)*
        #constraint_checks
    })
}

fn validate_binding_fields(
    fields: &[FieldInfo],
    idents: &[Ident],
    krate: &Path,
) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for (field, ident) in fields.iter().zip(idents) {
        stmts.push(validate_value(
            quote! { #ident },
            &field.wire_name,
            is_option(&field.ty),
            &field.checks,
            None,
            true,
            krate,
        )?);
    }
    Ok(quote! { #(#stmts)* })
}

pub(crate) fn validate_value(
    owned_access: TokenStream,
    field_name: &str,
    is_opt: bool,
    checks: &[Check],
    self_access: Option<TokenStream>,
    already_ref: bool,
    krate: &Path,
) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    let place = if already_ref {
        quote! { #owned_access }
    } else {
        quote! { &(#owned_access) }
    };
    for check in checks {
        if is_opt && !matches!(check, Check::Nested) {
            let inner = quote! { __v };
            let check_stmt = check_tokens(
                check,
                quote! { #field_name },
                &inner,
                self_access.as_ref(),
                quote! { __issues },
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
            let check_stmt = check_tokens(
                check,
                quote! { #field_name },
                &quote! { #owned_access },
                self_access.as_ref(),
                quote! { __issues },
                krate,
            )?;
            stmts.push(check_stmt);
        } else {
            let check_stmt = check_tokens(
                check,
                quote! { #field_name },
                &place,
                self_access.as_ref(),
                quote! { __issues },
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
                    let __key_field = ::std::format!("{}.{__k}", #field_expr);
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
                    let __val_field = ::std::format!("{}.{__k}", #field_expr);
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
        Check::Nested => quote! {
            {
                #[allow(unused_imports)]
                use #krate::Validate as _;
                if let ::core::result::Result::Err(__inner) = (#access).validate_with(ctx) {
                    #sink.extend(#krate::prefix_nested(#field_expr, __inner));
                }
            }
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
    })
}

fn constraint_tokens(constraints: &[Constraint], krate: &Path) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for c in constraints {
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

fn variant_constraint_tokens(constraints: &[Constraint], krate: &Path) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for c in constraints {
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

fn constraint_spec_tokens(constraints: &[Constraint], krate: &Path) -> Vec<TokenStream> {
    constraints
        .iter()
        .map(|c| {
            let code = &c.code;
            let field = &c.field;
            let expr = &c.expr;
            let detail = quote!(#expr).to_string();
            quote! {
                __inv.push(#krate::InvariantSpec {
                    code: #code.to_string(),
                    field: ::core::option::Option::Some(#field.to_string()),
                    kind: "constraint".to_string(),
                    detail: #detail.to_string(),
                });
            }
        })
        .collect()
}

fn struct_schema(
    name: &Ident,
    fields: &[FieldInfo],
    constraints: &[Constraint],
    krate: &Path,
) -> Result<TokenStream> {
    let field_schemas = field_schema_tokens(fields, krate)?;
    let field_invariants = field_invariant_tokens(fields, krate)?;
    let constraint_specs = constraint_spec_tokens(constraints, krate);
    Ok(quote! {
        {
            let __fields = vec![#(#field_schemas),*];
            let mut __inv: ::std::vec::Vec<#krate::InvariantSpec> = ::std::vec::Vec::new();
            #(#field_invariants)*
            #(#constraint_specs)*
            #krate::ModelSchema {
                name: stringify!(#name).to_string(),
                kind: #krate::ModelKind::Struct,
                tag: ::core::option::Option::None,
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

fn field_schema_tokens(fields: &[FieldInfo], krate: &Path) -> Result<Vec<TokenStream>> {
    let mut out = Vec::new();
    for field in fields {
        let name = &field.wire_name;
        let type_name = type_name_string(&field.ty);
        let optional = is_option(&field.ty);
        let norms_expr = normalizer_vec_expr(&field.norms, &field.checks, krate);
        let inv_expr = invariant_vec_expr(quote! { #name }, &field.checks, krate);
        let items_expr = sub_schema_expr(
            field.checks.iter().find_map(|c| match c {
                Check::Each { norms, checks } => Some((norms.as_slice(), checks.as_slice())),
                _ => None,
            }),
            &format!("{name}[]"),
            "item",
            krate,
        );
        let keys_expr = sub_schema_expr(
            field.checks.iter().find_map(|c| match c {
                Check::Keys { checks } => Some((&[][..], checks.as_slice())),
                _ => None,
            }),
            &format!("{name}.key"),
            "String",
            krate,
        );
        let values_expr = sub_schema_expr(
            field.checks.iter().find_map(|c| match c {
                Check::Values { norms, checks } => Some((norms.as_slice(), checks.as_slice())),
                _ => None,
            }),
            &format!("{name}.value"),
            "value",
            krate,
        );
        out.push(quote! {
            #krate::FieldSchema {
                name: #name.to_string(),
                type_name: #type_name.to_string(),
                optional: #optional,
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
    krate: &Path,
) -> TokenStream {
    let Some((norms, checks)) = sub else {
        return quote! { ::core::option::Option::None };
    };
    let norms_expr = normalizer_vec_expr(norms, checks, krate);
    let inv_expr = invariant_vec_expr(quote! { #name }, checks, krate);
    quote! {
        ::core::option::Option::Some(::std::boxed::Box::new(#krate::FieldSchema {
            name: #name.to_string(),
            type_name: #type_name.to_string(),
            optional: false,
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

fn field_invariant_tokens(fields: &[FieldInfo], krate: &Path) -> Result<Vec<TokenStream>> {
    let mut out = Vec::new();
    for field in fields {
        let name = &field.wire_name;
        let inv_expr = invariant_vec_expr(quote! { #name }, &field.checks, krate);
        out.push(quote! { __inv.extend(#inv_expr); });
    }
    Ok(out)
}

pub(crate) fn invariant_vec_expr(
    field_expr: TokenStream,
    checks: &[Check],
    krate: &Path,
) -> TokenStream {
    let mut stmts = Vec::new();
    for check in checks {
        stmts.push(one_check_spec_stmt(field_expr.clone(), check, krate));
    }
    quote! {{
        let mut __specs: ::std::vec::Vec<#krate::InvariantSpec> = ::std::vec::Vec::new();
        #(#stmts)*
        __specs
    }}
}

fn one_check_spec_stmt(field_expr: TokenStream, check: &Check, krate: &Path) -> TokenStream {
    let push_one = |code: &str, kind: &str, detail: String| {
        quote! {
            __specs.push(#krate::InvariantSpec {
                code: #code.to_string(),
                field: ::core::option::Option::Some(#field_expr.to_string()),
                kind: #kind.to_string(),
                detail: #detail.to_string(),
            });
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
                s.extend(push_one("TIMESTAMP_TOO_SMALL", "timestamp_min", v.to_string()));
            }
            if let Some(v) = max {
                s.extend(push_one("TIMESTAMP_TOO_LARGE", "timestamp_max", v.to_string()));
            }
            if *after_now {
                s.extend(push_one("TIMESTAMP_NOT_AFTER_NOW", "timestamp_after_now", "after_now".into()));
            }
            if *before_now {
                s.extend(push_one("TIMESTAMP_NOT_BEFORE_NOW", "timestamp_before_now", "before_now".into()));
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
                                    "{{\"code\":\"{}\",\"kind\":\"{}\",\"detail\":\"{}\"}}",
                                    it.code.replace('\\', "\\\\").replace('"', "\\\""),
                                    it.kind.replace('\\', "\\\\").replace('"', "\\\""),
                                    it.detail.replace('\\', "\\\\").replace('"', "\\\"")
                                )
                            })
                            .collect();
                        ::std::format!("[{}]", __parts.join(","))
                    }
                });
            }
            quote! {
                {
                    let __f = #field_expr;
                    let __branches = vec![#(#branch_exprs),*];
                    let __detail = ::std::format!("[{}]", __branches.join(","));
                    __specs.push(#krate::InvariantSpec {
                        code: "ANY_FAILED".to_string(),
                        field: ::core::option::Option::Some(__f.to_string()),
                        kind: "any".to_string(),
                        detail: __detail,
                    });
                }
            }
        }
        Check::Not(inner) => {
            let inner_vec = invariant_vec_expr(quote! { __f }, std::slice::from_ref(inner), krate);
            quote! {
                {
                    let __f = #field_expr;
                    let __items = #inner_vec;
                    let __parts: ::std::vec::Vec<::std::string::String> = __items
                        .iter()
                        .map(|it| {
                            ::std::format!(
                                "{{\"code\":\"{}\",\"kind\":\"{}\",\"detail\":\"{}\"}}",
                                it.code.replace('\\', "\\\\").replace('"', "\\\""),
                                it.kind.replace('\\', "\\\\").replace('"', "\\\""),
                                it.detail.replace('\\', "\\\\").replace('"', "\\\"")
                            )
                        })
                        .collect();
                    __specs.push(#krate::InvariantSpec {
                        code: "NOT_FAILED".to_string(),
                        field: ::core::option::Option::Some(__f.to_string()),
                        kind: "not".to_string(),
                        detail: ::std::format!("[{}]", __parts.join(",")),
                    });
                }
            }
        }
        Check::Nested => push_one("NESTED", "nested", "nested".into()),
        Check::BoolIsTrue => push_one("BOOL_NOT_TRUE", "bool", "is_true".into()),
        Check::Rule(path) => {
            let inv_fn = companion_path(path, "pactum_invariants");
            quote! { __specs.extend(#inv_fn(&#field_expr)); }
        }
        Check::With { code, reason, .. } => push_one(code, "with", reason.clone()),
    }
}

fn json_quote(s: &str) -> String {
    let escaped = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t");
    format!("\"{escaped}\"")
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
