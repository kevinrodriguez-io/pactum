use heck::ToUpperCamelCase;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Error, Expr, Fields, Ident, Path, Result, Type};

use crate::scope::ScopeConfig;

pub(crate) mod async_validate;
pub(crate) mod normalize;
pub(crate) mod parse;
pub(crate) mod schema;
pub(crate) mod validate;

pub(crate) use normalize::normalize_value;
pub(crate) use parse::{parse_metas, parse_one_check, parse_one_norm};
pub(crate) use schema::{invariant_vec_expr, normalizer_vec_expr};
pub(crate) use validate::check_tokens;

use async_validate::{
    enum_async_impl, struct_async_impl, validate_resolver_requirements, EnumVariantAsyncInput,
};
use normalize::{normalize_binding_fields, normalize_fields};
use parse::{
    collect_fields, collect_unnamed_fields, field_ident, parse_constraints,
    parse_pactum_container_opts, parse_reply, parse_serde_attrs, reject_misplaced_field_attrs,
    reply_assert_tokens, reply_short_name,
};
use schema::{
    constraint_spec_tokens, field_invariant_tokens, field_schema_tokens, struct_schema,
};
use validate::{
    constraint_tokens, validate_binding_fields_for_scope, validate_fields_for_scope,
    variant_constraint_tokens,
};

pub(crate) struct PactumContainerOpts {
    pub crate_path: Option<Path>,
    pub unscoped_resolver: Option<Vec<syn::TypeParamBound>>,
    pub scopes: Vec<ScopeConfig>,
    pub ts_type: Option<String>,
    pub deprecated: bool,
}

#[derive(Clone)]
pub(crate) struct ResolvedScope {
    pub name: String,
    pub ty: TokenStream,
    pub resolver: Option<Vec<syn::TypeParamBound>>,
    pub feature: Option<String>,
    pub generated_zst: Option<Ident>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum RenameRule {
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
    pub(crate) fn from_str(s: &str) -> Option<Self> {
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

    /// Exact `serde_derive` field case conversion (`internals/case.rs::apply_to_field`).
    pub(crate) fn apply_field(self, raw_ident: &str) -> String {
        let field = raw_ident.strip_prefix("r#").unwrap_or(raw_ident);
        match self {
            Self::None | Self::SnakeCase => field.to_owned(),
            Self::LowerCase => field.to_ascii_lowercase(),
            Self::UpperCase | Self::ScreamingSnakeCase => field.to_ascii_uppercase(),
            Self::PascalCase => {
                let mut pascal = String::with_capacity(field.len());
                let mut capitalize = true;
                for ch in field.chars() {
                    if ch == '_' {
                        capitalize = true;
                    } else if capitalize {
                        pascal.push(ch.to_ascii_uppercase());
                        capitalize = false;
                    } else {
                        pascal.push(ch);
                    }
                }
                pascal
            }
            Self::CamelCase => {
                let pascal = Self::PascalCase.apply_field(field);
                let mut chars = pascal.chars();
                match chars.next() {
                    Some(first) => first.to_ascii_lowercase().to_string() + chars.as_str(),
                    None => String::new(),
                }
            }
            Self::KebabCase => field.replace('_', "-"),
            Self::ScreamingKebabCase => Self::ScreamingSnakeCase.apply_field(field).replace('_', "-"),
        }
    }

    /// Exact `serde_derive` variant case conversion (`internals/case.rs::apply_to_variant`).
    pub(crate) fn apply_variant(self, raw_ident: &str) -> String {
        let variant = raw_ident.strip_prefix("r#").unwrap_or(raw_ident);
        match self {
            Self::None | Self::PascalCase => variant.to_owned(),
            Self::LowerCase => variant.to_ascii_lowercase(),
            Self::UpperCase => variant.to_ascii_uppercase(),
            Self::CamelCase => {
                let mut chars = variant.chars();
                match chars.next() {
                    Some(first) => first.to_ascii_lowercase().to_string() + chars.as_str(),
                    None => String::new(),
                }
            }
            Self::SnakeCase => {
                let mut snake = String::with_capacity(variant.len() + 4);
                for (i, ch) in variant.char_indices() {
                    if i > 0 && ch.is_uppercase() {
                        snake.push('_');
                    }
                    snake.push(ch.to_ascii_lowercase());
                }
                snake
            }
            Self::ScreamingSnakeCase => Self::SnakeCase.apply_variant(variant).to_ascii_uppercase(),
            Self::KebabCase => Self::SnakeCase.apply_variant(variant).replace('_', "-"),
            Self::ScreamingKebabCase => {
                Self::ScreamingSnakeCase.apply_variant(variant).replace('_', "-")
            }
        }
    }
}

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct SerdeAttrs {
    pub rename: Option<String>,
    pub rename_all: RenameRule,
    pub rename_all_fields: Option<RenameRule>,
    pub tag: Option<String>,
    pub content: Option<String>,
    pub untagged: bool,
    pub transparent: bool,
    pub skip: bool,
    pub skip_serializing: bool,
    pub skip_deserializing: bool,
    pub skip_serializing_if: bool,
    pub default: bool,
    pub flatten: bool,
}

#[derive(Clone)]
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct FieldInfo {
    pub ident: Option<Ident>,
    pub tuple_index: Option<usize>,
    pub wire_name: String,
    pub ty: Type,
    pub skipped: bool,
    pub skip_serializing_if: bool,
    pub has_default: bool,
    pub flatten: bool,
    pub doc: Option<String>,
    pub deprecated: bool,
    pub ts_type: Option<String>,
    pub norms: Vec<Norm>,
    pub checks: Vec<Check>,
}

impl FieldInfo {
    /// `self.field` / `self.0` accessor for struct fields (None for enum bindings).
    pub(crate) fn member_access(&self) -> Option<TokenStream> {
        if let Some(ident) = &self.ident {
            Some(quote! { self.#ident })
        } else {
            self.tuple_index.map(|i| {
                let idx = syn::Index::from(i);
                quote! { self.#idx }
            })
        }
    }

    /// Field name used when reporting validation issues. Flattened fields and
    /// newtype payloads report issues at the parent level.
    pub(crate) fn issue_name(&self) -> &str {
        if self.flatten {
            ""
        } else {
            &self.wire_name
        }
    }

    pub(crate) fn schema_optional(&self) -> bool {
        parse::is_option(&self.ty) || self.skip_serializing_if || self.has_default
    }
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
    Ipv4,
    Ipv6,
    Ip,
    Hostname,
    Semver,
    Hex,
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
    Scoped {
        scope: String,
        checks: Vec<Check>,
    },
    Resolve {
        method: Ident,
        code: String,
        reason: String,
        always: bool,
    },
    AsyncWith {
        func: Box<Expr>,
        code: String,
        reason: String,
        always: bool,
    },
    AsyncRule {
        path: Path,
        always: bool,
    },
    AsyncNested,
}

#[derive(Clone)]
pub(crate) enum PhoneLocale {
    Static(String),
    Field(Ident),
}

#[derive(Clone)]
pub(crate) enum AsyncConstraintKind {
    With(Expr),
    Resolve(Ident),
}

#[derive(Clone)]
pub(crate) struct Constraint {
    pub expr: Expr,
    pub code: String,
    pub field: String,
    pub explicit_field: bool,
    pub reason: String,
    pub scope: Option<String>,
    pub async_kind: Option<AsyncConstraintKind>,
    pub always: bool,
}

pub(crate) fn companion_path(path: &Path, suffix: &str) -> Path {
    let mut out = path.clone();
    if let Some(last) = out.segments.last_mut() {
        last.ident = format_ident!("{}_{}", last.ident, suffix);
    }
    out
}

pub(crate) fn cfg_attr_for_feature(feature: Option<&str>) -> TokenStream {
    match feature {
        Some(f) => quote! { #[cfg(feature = #f)] },
        None => TokenStream::new(),
    }
}

fn resolve_scopes(
    model_name: &Ident,
    opts: &PactumContainerOpts,
    referenced_scopes: &[String],
    krate: &Path,
) -> Vec<ResolvedScope> {
    let mut ordered_names = vec!["server".to_string(), "client".to_string()];
    for s in &opts.scopes {
        let sname = s.name.to_string();
        if !ordered_names.contains(&sname) {
            ordered_names.push(sname);
        }
    }
    for s in referenced_scopes {
        if !ordered_names.contains(s) {
            ordered_names.push(s.clone());
        }
    }

    ordered_names
        .into_iter()
        .map(|name| {
            let cfg = opts.scopes.iter().find(|s| s.name == name.as_str());
            let resolver = cfg.and_then(|c| c.resolver.clone());
            let feature = cfg.and_then(|c| c.feature.clone());
            let scope_type = cfg.and_then(|c| c.scope_type.clone());
            let (ty, generated_zst) = match name.as_str() {
                "server" => (quote! { #krate::Server }, None),
                "client" => (quote! { #krate::Client }, None),
                _ => {
                    if let Some(p) = scope_type {
                        (quote! { #p }, None)
                    } else {
                        let zst = format_ident!("{model_name}{}Scope", name.to_upper_camel_case());
                        (quote! { #zst }, Some(zst))
                    }
                }
            };
            ResolvedScope {
                name,
                ty,
                resolver,
                feature,
                generated_zst,
            }
        })
        .collect()
}

fn scope_feature_map(scopes: &[ResolvedScope]) -> Vec<(String, Option<String>)> {
    scopes
        .iter()
        .map(|s| (s.name.clone(), s.feature.clone()))
        .collect()
}

fn collect_referenced_scopes(
    fields_groups: &[&[FieldInfo]],
    constraints_groups: &[&[Constraint]],
) -> Vec<String> {
    let mut out = Vec::new();
    let mut push_scope = |s: &str| {
        if !out.iter().any(|x| x == s) {
            out.push(s.to_string());
        }
    };
    for fields in fields_groups {
        for f in *fields {
            for c in &f.checks {
                if let Check::Scoped { scope, .. } = c {
                    push_scope(scope);
                }
            }
        }
    }
    for constraints in constraints_groups {
        for c in *constraints {
            if let Some(s) = &c.scope {
                push_scope(s);
            }
        }
    }
    out
}

#[allow(clippy::too_many_lines)]
pub fn expand(input: &DeriveInput, default_crate: &str) -> Result<TokenStream> {
    reject_misplaced_field_attrs(&input.attrs, "container")?;
    let opts = parse_pactum_container_opts(&input.attrs)?;
    let krate = match &opts.crate_path {
        Some(p) => p.clone(),
        None => syn::parse_str::<Path>(default_crate)?,
    };
    let vis = &input.vis;
    let name = &input.ident;
    let unraw_name = name.unraw().to_string();
    let generics = &input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let constraints = parse_constraints(&input.attrs)?;
    let container_serde = parse_serde_attrs(&input.attrs);

    match &input.data {
        Data::Struct(data) => {
            if parse_reply(&input.attrs)?.is_some() {
                return Err(Error::new(
                    name.span(),
                    "#[reply(...)] is only supported on enum variants",
                ));
            }
            let is_unit_struct = matches!(data.fields, Fields::Unit);
            let fields = collect_fields(
                &data.fields,
                container_serde.rename_all,
                container_serde.default,
            )?;
            let referenced = collect_referenced_scopes(&[&fields], &[&constraints]);
            let scopes = resolve_scopes(name, &opts, &referenced, &krate);
            let scope_feats = scope_feature_map(&scopes);

            validate_resolver_requirements(name, &opts, &scopes, &[&fields], &[&constraints])?;

            let norm = normalize_fields(&fields, &krate);
            let validate = validate_fields_for_scope(&fields, &constraints, None, &krate)?;
            let schema = struct_schema(
                &unraw_name,
                &fields,
                is_unit_struct,
                container_serde.transparent,
                &constraints,
                &scope_feats,
                opts.ts_type.as_deref(),
                parse::extract_doc(&input.attrs).as_deref(),
                opts.deprecated || parse::is_deprecated(&input.attrs),
                &krate,
            )?;

            let custom_zsts: Vec<_> = scopes
                .iter()
                .filter_map(|s| {
                    let zst = s.generated_zst.as_ref()?;
                    let cfg = cfg_attr_for_feature(s.feature.as_deref());
                    Some(quote! {
                        #cfg
                        #[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::marker::Copy, ::core::default::Default, ::core::cmp::PartialEq, ::core::cmp::Eq)]
                        #vis struct #zst;
                    })
                })
                .collect();

            let mut scoped_impls = Vec::new();
            for sc in &scopes {
                let scope_ty = &sc.ty;
                let cfg = cfg_attr_for_feature(sc.feature.as_deref());
                let nested_scope_ty = if sc.generated_zst.is_some() {
                    None
                } else {
                    Some(scope_ty)
                };
                let body = validate_fields_for_scope(
                    &fields,
                    &constraints,
                    Some((&sc.name, nested_scope_ty)),
                    &krate,
                )?;
                scoped_impls.push(quote! {
                    #cfg
                    impl #impl_generics #krate::ScopedValidate<#scope_ty> for #name #ty_generics #where_clause {
                        fn validate_scoped_with(
                            &self,
                            __pactum_ctx: &#krate::ValidationContext,
                        ) -> ::core::result::Result<(), ::std::vec::Vec<#krate::FieldIssue>> {
                            let mut __issues = ::std::vec::Vec::new();
                            #body
                            if __issues.is_empty() {
                                ::core::result::Result::Ok(())
                            } else {
                                ::core::result::Result::Err(__issues)
                            }
                        }
                    }
                });
            }

            let mut async_impls = Vec::new();
            async_impls.push(struct_async_impl(
                name,
                generics,
                &fields,
                &constraints,
                None,
                &quote! { () },
                &quote! { () },
                opts.unscoped_resolver.as_deref(),
                None,
                &krate,
            ));
            for sc in &scopes {
                let child_scope_ty = if sc.generated_zst.is_some() {
                    quote! { () }
                } else {
                    sc.ty.clone()
                };
                async_impls.push(struct_async_impl(
                    name,
                    generics,
                    &fields,
                    &constraints,
                    Some(&sc.name),
                    &sc.ty,
                    &child_scope_ty,
                    sc.resolver.as_deref(),
                    sc.feature.as_deref(),
                    &krate,
                ));
            }

            Ok(quote! {
                #(#custom_zsts)*

                impl #impl_generics #krate::Normalize for #name #ty_generics #where_clause {
                    fn normalize(&mut self) {
                        #norm
                    }
                }

                impl #impl_generics #krate::Validate for #name #ty_generics #where_clause {
                    fn validate_with(
                        &self,
                        __pactum_ctx: &#krate::ValidationContext,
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

                #(#scoped_impls)*
                #(#async_impls)*

                impl #impl_generics #krate::DescribeModel for #name #ty_generics #where_clause {
                    fn model_schema() -> #krate::ModelSchema {
                        #schema
                    }
                }
            })
        }
        Data::Enum(data) => {
            struct VariantCompiled {
                vname: Ident,
                kind: VariantFieldsKind,
                fields: Vec<FieldInfo>,
                field_idents: Vec<Ident>,
                constraints: Vec<Constraint>,
            }
            enum VariantFieldsKind {
                Unit,
                Named,
                Unnamed,
            }

            let mut compiled_variants = Vec::new();
            let mut norm_arms = Vec::new();
            let mut command_specs = Vec::new();
            let mut variant_schemas = Vec::new();
            let mut reply_assertions = Vec::new();
            let mut reply_count = 0usize;

            let mut all_fields_vecs: Vec<Vec<FieldInfo>> = Vec::new();
            let mut all_constraints_vecs: Vec<Vec<Constraint>> = Vec::new();

            for variant in &data.variants {
                reject_misplaced_field_attrs(&variant.attrs, "enum variant")?;
                let vname = &variant.ident;
                let variant_constraints = parse_constraints(&variant.attrs)?;
                all_constraints_vecs.push(variant_constraints.clone());

                match &variant.fields {
                    Fields::Unit => {
                        all_fields_vecs.push(Vec::new());
                        compiled_variants.push(VariantCompiled {
                            vname: vname.clone(),
                            kind: VariantFieldsKind::Unit,
                            fields: Vec::new(),
                            field_idents: Vec::new(),
                            constraints: variant_constraints,
                        });
                    }
                    Fields::Named(_) => {
                        let variant_serde = parse_serde_attrs(&variant.attrs);
                        let effective_field_rename =
                            if !matches!(variant_serde.rename_all, RenameRule::None) {
                                variant_serde.rename_all
                            } else {
                                container_serde.rename_all_fields.unwrap_or(RenameRule::None)
                            };
                        let fields = collect_fields(
                            &variant.fields,
                            effective_field_rename,
                            variant_serde.default,
                        )?;
                        let field_idents: Vec<_> = fields
                            .iter()
                            .enumerate()
                            .map(|(i, f)| field_ident(i, f.ident.as_ref()))
                            .collect();
                        all_fields_vecs.push(fields.clone());
                        compiled_variants.push(VariantCompiled {
                            vname: vname.clone(),
                            kind: VariantFieldsKind::Named,
                            fields,
                            field_idents,
                            constraints: variant_constraints,
                        });
                    }
                    Fields::Unnamed(unnamed) => {
                        let fields = collect_unnamed_fields(unnamed)?;
                        let field_idents: Vec<_> =
                            (0..fields.len()).map(|i| format_ident!("__f{i}")).collect();
                        all_fields_vecs.push(fields.clone());
                        compiled_variants.push(VariantCompiled {
                            vname: vname.clone(),
                            kind: VariantFieldsKind::Unnamed,
                            fields,
                            field_idents,
                            constraints: variant_constraints,
                        });
                    }
                }
            }

            let field_slices: Vec<&[FieldInfo]> =
                all_fields_vecs.iter().map(Vec::as_slice).collect();
            let mut constraint_slices: Vec<&[Constraint]> = vec![constraints.as_slice()];
            for vc in &all_constraints_vecs {
                constraint_slices.push(vc.as_slice());
            }

            let referenced = collect_referenced_scopes(&field_slices, &constraint_slices);
            let scopes = resolve_scopes(name, &opts, &referenced, &krate);
            let scope_feats = scope_feature_map(&scopes);

            validate_resolver_requirements(
                name,
                &opts,
                &scopes,
                &field_slices,
                &constraint_slices,
            )?;

            for (variant, cv) in data.variants.iter().zip(compiled_variants.iter()) {
                let vname = &cv.vname;
                let variant_serde = parse_serde_attrs(&variant.attrs);
                let wire_vname = variant_serde.rename.unwrap_or_else(|| {
                    container_serde
                        .rename_all
                        .apply_variant(&vname.unraw().to_string())
                });
                let reply = parse_reply(&variant.attrs)?;
                if reply.is_some() {
                    reply_count += 1;
                }
                let v_doc_expr =
                    schema::opt_str_tokens(parse::extract_doc(&variant.attrs).as_deref());
                let v_dep = parse::is_deprecated(&variant.attrs);

                match cv.kind {
                    VariantFieldsKind::Unit => {
                        norm_arms.push(quote! { Self::#vname => {} });
                        let v_inv_specs =
                            constraint_spec_tokens(&cv.constraints, &scope_feats, &krate);
                        if let Some(reply_path) = reply {
                            let reply_name = reply_short_name(&reply_path);
                            reply_assertions.push(reply_assert_tokens(&reply_path, &krate));
                            command_specs.push(quote! {
                                #krate::CommandSpec {
                                    name: #wire_vname.to_string(),
                                    doc: #v_doc_expr,
                                    deprecated: #v_dep,
                                    reply: #reply_name.to_string(),
                                    fields: ::std::vec::Vec::new(),
                                    invariants: {
                                        let mut __inv: ::std::vec::Vec<#krate::InvariantSpec> = ::std::vec::Vec::new();
                                        #(#v_inv_specs)*
                                        __inv
                                    },
                                }
                            });
                        } else {
                            variant_schemas.push(quote! {
                                #krate::VariantSchema {
                                    name: #wire_vname.to_string(),
                                    doc: #v_doc_expr,
                                    deprecated: #v_dep,
                                    fields: ::std::vec::Vec::new(),
                                    tuple: false,
                                    invariants: {
                                        let mut __inv: ::std::vec::Vec<#krate::InvariantSpec> = ::std::vec::Vec::new();
                                        #(#v_inv_specs)*
                                        __inv
                                    },
                                }
                            });
                        }
                    }
                    VariantFieldsKind::Named => {
                        let field_idents = &cv.field_idents;
                        let norm_body = normalize_binding_fields(&cv.fields, field_idents, &krate);
                        norm_arms.push(quote! {
                            Self::#vname { #(ref mut #field_idents),* } => {
                                #norm_body
                            }
                        });

                        let field_schemas = field_schema_tokens(&cv.fields, &scope_feats, &krate)?;
                        let mut invariants =
                            field_invariant_tokens(&cv.fields, &scope_feats, &krate)?;
                        invariants.extend(constraint_spec_tokens(
                            &cv.constraints,
                            &scope_feats,
                            &krate,
                        ));

                        if let Some(reply_path) = reply {
                            let reply_name = reply_short_name(&reply_path);
                            reply_assertions.push(reply_assert_tokens(&reply_path, &krate));
                            command_specs.push(quote! {
                                #krate::CommandSpec {
                                    name: #wire_vname.to_string(),
                                    doc: #v_doc_expr,
                                    deprecated: #v_dep,
                                    reply: #reply_name.to_string(),
                                    fields: ::std::vec![#(#field_schemas),*],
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
                                    doc: #v_doc_expr,
                                    deprecated: #v_dep,
                                    fields: ::std::vec![#(#field_schemas),*],
                                    tuple: false,
                                    invariants: {
                                        let mut __inv: ::std::vec::Vec<#krate::InvariantSpec> = ::std::vec::Vec::new();
                                        #(#invariants)*
                                        __inv
                                    },
                                }
                            });
                        }
                    }
                    VariantFieldsKind::Unnamed => {
                        let field_idents = &cv.field_idents;
                        let norm_body = normalize_binding_fields(&cv.fields, field_idents, &krate);
                        norm_arms.push(quote! {
                            Self::#vname(#(ref mut #field_idents),*) => {
                                #norm_body
                            }
                        });

                        let field_schemas = field_schema_tokens(&cv.fields, &scope_feats, &krate)?;
                        let mut invariants =
                            field_invariant_tokens(&cv.fields, &scope_feats, &krate)?;
                        invariants.extend(constraint_spec_tokens(
                            &cv.constraints,
                            &scope_feats,
                            &krate,
                        ));
                        if let Some(reply_path) = reply {
                            let reply_name = reply_short_name(&reply_path);
                            reply_assertions.push(reply_assert_tokens(&reply_path, &krate));
                            command_specs.push(quote! {
                                #krate::CommandSpec {
                                    name: #wire_vname.to_string(),
                                    doc: #v_doc_expr,
                                    deprecated: #v_dep,
                                    reply: #reply_name.to_string(),
                                    fields: ::std::vec![#(#field_schemas),*],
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
                                    doc: #v_doc_expr,
                                    deprecated: #v_dep,
                                    fields: ::std::vec![#(#field_schemas),*],
                                    tuple: true,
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

            if reply_count > 0 && reply_count != data.variants.len() {
                return Err(Error::new(
                    name.span(),
                    "command enums must annotate every variant with #[reply(...)]",
                ));
            }
            let is_command_enum = reply_count > 0;

            let build_validate_arms =
                |scope: Option<(&str, Option<&TokenStream>)>| -> Result<Vec<TokenStream>> {
                    let mut arms = Vec::new();
                    for cv in &compiled_variants {
                        let vname = &cv.vname;
                        let field_idents = &cv.field_idents;
                        match cv.kind {
                            VariantFieldsKind::Unit => {
                                let vc = variant_constraint_tokens(
                                    &cv.constraints,
                                    field_idents,
                                    false,
                                    scope.map(|(s, _)| s),
                                    &krate,
                                );
                                arms.push(quote! { Self::#vname => { #vc } });
                            }
                            VariantFieldsKind::Named => {
                                let vb = validate_binding_fields_for_scope(
                                    &cv.fields,
                                    field_idents,
                                    true,
                                    scope,
                                    &krate,
                                )?;
                                let vc = variant_constraint_tokens(
                                    &cv.constraints,
                                    field_idents,
                                    true,
                                    scope.map(|(s, _)| s),
                                    &krate,
                                );
                                arms.push(quote! {
                                    Self::#vname { #(ref #field_idents),* } => {
                                        #vb
                                        #vc
                                    }
                                });
                            }
                            VariantFieldsKind::Unnamed => {
                                let vb = validate_binding_fields_for_scope(
                                    &cv.fields,
                                    field_idents,
                                    false,
                                    scope,
                                    &krate,
                                )?;
                                let vc = variant_constraint_tokens(
                                    &cv.constraints,
                                    field_idents,
                                    false,
                                    scope.map(|(s, _)| s),
                                    &krate,
                                );
                                arms.push(quote! {
                                    Self::#vname(#(ref #field_idents),*) => {
                                        #vb
                                        #vc
                                    }
                                });
                            }
                        }
                    }
                    Ok(arms)
                };

            let validate_arms = build_validate_arms(None)?;
            let constraint_checks = constraint_tokens(&constraints, None, &krate);

            let custom_zsts: Vec<_> = scopes
                .iter()
                .filter_map(|s| {
                    let zst = s.generated_zst.as_ref()?;
                    let cfg = cfg_attr_for_feature(s.feature.as_deref());
                    Some(quote! {
                        #cfg
                        #[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::marker::Copy, ::core::default::Default, ::core::cmp::PartialEq, ::core::cmp::Eq)]
                        #vis struct #zst;
                    })
                })
                .collect();

            let mut scoped_impls = Vec::new();
            for sc in &scopes {
                let scope_ty = &sc.ty;
                let cfg = cfg_attr_for_feature(sc.feature.as_deref());
                let nested_scope_ty = if sc.generated_zst.is_some() {
                    None
                } else {
                    Some(scope_ty)
                };
                let arms = build_validate_arms(Some((&sc.name, nested_scope_ty)))?;
                let cc = constraint_tokens(&constraints, Some(&sc.name), &krate);
                scoped_impls.push(quote! {
                    #cfg
                    impl #impl_generics #krate::ScopedValidate<#scope_ty> for #name #ty_generics #where_clause {
                        fn validate_scoped_with(
                            &self,
                            __pactum_ctx: &#krate::ValidationContext,
                        ) -> ::core::result::Result<(), ::std::vec::Vec<#krate::FieldIssue>> {
                            let mut __issues = ::std::vec::Vec::new();
                            match self {
                                #(#arms),*
                            }
                            #cc
                            if __issues.is_empty() {
                                ::core::result::Result::Ok(())
                            } else {
                                ::core::result::Result::Err(__issues)
                            }
                        }
                    }
                });
            }

            let enum_variant_inputs: Vec<EnumVariantAsyncInput<'_>> = compiled_variants
                .iter()
                .map(|cv| EnumVariantAsyncInput {
                    vname: &cv.vname,
                    is_unit: matches!(cv.kind, VariantFieldsKind::Unit),
                    is_named: matches!(cv.kind, VariantFieldsKind::Named),
                    fields: &cv.fields,
                    field_idents: &cv.field_idents,
                    constraints: &cv.constraints,
                })
                .collect();

            let mut async_impls = Vec::new();
            async_impls.push(enum_async_impl(
                name,
                generics,
                &enum_variant_inputs,
                &constraints,
                None,
                &quote! { () },
                &quote! { () },
                opts.unscoped_resolver.as_deref(),
                None,
                &krate,
            ));
            for sc in &scopes {
                let child_scope_ty = if sc.generated_zst.is_some() {
                    quote! { () }
                } else {
                    sc.ty.clone()
                };
                async_impls.push(enum_async_impl(
                    name,
                    generics,
                    &enum_variant_inputs,
                    &constraints,
                    Some(&sc.name),
                    &sc.ty,
                    &child_scope_ty,
                    sc.resolver.as_deref(),
                    sc.feature.as_deref(),
                    &krate,
                ));
            }

            let enum_constraint_specs = constraint_spec_tokens(&constraints, &scope_feats, &krate);
            let tag_expr = if let Some(t) = &container_serde.tag {
                quote! { ::core::option::Option::Some(#t.to_string()) }
            } else {
                quote! { ::core::option::Option::None }
            };
            let content_expr = if let Some(c) = &container_serde.content {
                quote! { ::core::option::Option::Some(#c.to_string()) }
            } else {
                quote! { ::core::option::Option::None }
            };
            let untagged_lit = container_serde.untagged;
            let model_doc_expr =
                schema::opt_str_tokens(parse::extract_doc(&input.attrs).as_deref());
            let model_dep = opts.deprecated || parse::is_deprecated(&input.attrs);
            let ts_type_expr = if let Some(t) = &opts.ts_type {
                quote! { ::core::option::Option::Some(#t.to_string()) }
            } else {
                quote! { ::core::option::Option::None }
            };
            let empty_enum = data.variants.is_empty();
            let norm_match = if empty_enum {
                quote! { match *self {} }
            } else {
                quote! {
                    match self {
                        #(#norm_arms),*
                    }
                }
            };
            let validate_match = if empty_enum {
                quote! { match *self {} }
            } else {
                quote! {
                    match self {
                        #(#validate_arms),*
                    }
                }
            };

            let schema = if is_command_enum {
                quote! {
                    {
                        let mut __schema = #krate::ModelSchema::command_enum(
                            #unraw_name,
                            ::std::vec![#(#command_specs),*],
                        );
                        __schema.tag = #tag_expr;
                        __schema.content = #content_expr;
                        __schema.untagged = #untagged_lit;
                        __schema.ts_type = #ts_type_expr;
                        __schema.doc = #model_doc_expr;
                        __schema.deprecated = #model_dep;
                        let mut __inv: ::std::vec::Vec<#krate::InvariantSpec> = ::std::vec::Vec::new();
                        #(#enum_constraint_specs)*
                        __schema.invariants.extend(__inv);
                        __schema
                    }
                }
            } else {
                quote! {
                    {
                        let __variants = ::std::vec![#(#variant_schemas),*];
                        let mut __inv: ::std::vec::Vec<#krate::InvariantSpec> = __variants
                            .iter()
                            .flat_map(|v| v.invariants.iter().cloned())
                            .collect();
                        #(#enum_constraint_specs)*
                        #krate::ModelSchema {
                            name: #unraw_name.to_string(),
                            kind: #krate::ModelKind::Enum,
                            tag: #tag_expr,
                            content: #content_expr,
                            untagged: #untagged_lit,
                            ts_type: #ts_type_expr,
                            doc: #model_doc_expr,
                            deprecated: #model_dep,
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
                #(#custom_zsts)*

                impl #impl_generics #krate::Normalize for #name #ty_generics #where_clause {
                    fn normalize(&mut self) {
                        #norm_match
                    }
                }

                impl #impl_generics #krate::Validate for #name #ty_generics #where_clause {
                    fn validate_with(
                        &self,
                        __pactum_ctx: &#krate::ValidationContext,
                    ) -> ::core::result::Result<(), ::std::vec::Vec<#krate::FieldIssue>> {
                        let mut __issues = ::std::vec::Vec::new();
                        #validate_match
                        #constraint_checks
                        if __issues.is_empty() {
                            ::core::result::Result::Ok(())
                        } else {
                            ::core::result::Result::Err(__issues)
                        }
                    }
                }

                #(#scoped_impls)*
                #(#async_impls)*

                impl #impl_generics #krate::DescribeModel for #name #ty_generics #where_clause {
                    fn model_schema() -> #krate::ModelSchema {
                        #schema
                    }
                }
            })
        }
        Data::Union(u) => Err(Error::new(
            u.union_token.span(),
            "Model cannot be derived for unions",
        )),
    }
}

#[cfg(test)]
mod rename_tests {
    use super::RenameRule;

    #[test]
    fn exact_serde_field_and_variant_renames() {
        assert_eq!(RenameRule::SnakeCase.apply_field("_id"), "_id");
        assert_eq!(RenameRule::CamelCase.apply_field("oauth2token"), "oauth2token");
        assert_eq!(RenameRule::CamelCase.apply_field("r#type"), "type");
        assert_eq!(RenameRule::CamelCase.apply_field("r#ref_id"), "refId");

        assert_eq!(RenameRule::CamelCase.apply_variant("HTTPError"), "hTTPError");
        assert_eq!(RenameRule::SnakeCase.apply_variant("HTTPError"), "h_t_t_p_error");
        assert_eq!(RenameRule::PascalCase.apply_variant("HTTPError"), "HTTPError");
        assert_eq!(RenameRule::CamelCase.apply_variant("SendEmoji"), "sendEmoji");
    }
}
