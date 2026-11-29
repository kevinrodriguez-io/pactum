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

#[derive(Clone)]
struct ScopeConfig {
    name: String,
    resolver: Option<Vec<syn::TypeParamBound>>,
    feature: Option<String>,
    scope_type: Option<Path>,
}

struct PactumContainerOpts {
    crate_path: Option<Path>,
    unscoped_resolver: Option<Vec<syn::TypeParamBound>>,
    scopes: Vec<ScopeConfig>,
    ts_type: Option<String>,
}

#[derive(Clone)]
struct ResolvedScope {
    name: String,
    ty: TokenStream,
    resolver: Option<Vec<syn::TypeParamBound>>,
    feature: Option<String>,
    generated_zst: Option<Ident>,
}

fn parse_type_param_bounds(input: syn::parse::ParseStream<'_>) -> Result<Vec<syn::TypeParamBound>> {
    let mut bounds = Vec::new();
    loop {
        bounds.push(input.parse::<syn::TypeParamBound>()?);
        if input.peek(syn::Token![+]) {
            let _ = input.parse::<syn::Token![+]>()?;
        } else {
            break;
        }
    }
    Ok(bounds)
}

fn parse_scope_config(input: syn::parse::ParseStream<'_>) -> Result<ScopeConfig> {
    let name_ident: Ident = input.parse()?;
    let mut cfg = ScopeConfig {
        name: name_ident.to_string(),
        resolver: None,
        feature: None,
        scope_type: None,
    };
    while input.peek(syn::Token![,]) {
        let _ = input.parse::<syn::Token![,]>()?;
        if input.is_empty() {
            break;
        }
        let key: Ident = input.parse()?;
        input.parse::<syn::Token![=]>()?;
        match key.to_string().as_str() {
            "resolver" => {
                cfg.resolver = Some(parse_type_param_bounds(input)?);
            }
            "feature" => {
                let s: syn::LitStr = input.parse()?;
                cfg.feature = Some(s.value());
            }
            "scope_type" | "type" => {
                cfg.scope_type = Some(input.parse::<Path>()?);
            }
            other => {
                return Err(Error::new(
                    key.span(),
                    format!("unknown scope(...) argument `{other}`"),
                ));
            }
        }
    }
    Ok(cfg)
}

fn parse_pactum_container_opts(attrs: &[Attribute]) -> Result<PactumContainerOpts> {
    let mut out = PactumContainerOpts {
        crate_path: None,
        unscoped_resolver: None,
        scopes: Vec::new(),
        ts_type: None,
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
                } else {
                    input.parse::<syn::Token![=]>()?;
                    match key.to_string().as_str() {
                        "crate" => {
                            if input.peek(syn::LitStr) {
                                let s: syn::LitStr = input.parse()?;
                                out.crate_path = Some(syn::parse_str::<Path>(&s.value())?);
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

fn parse_pactum_field_opts(attrs: &[Attribute]) -> Result<Option<String>> {
    let mut ts_type = None;
    for attr in attrs {
        if !attr_path_is(attr, "pactum") && !attr_path_is(attr, "wire") {
            continue;
        }
        attr.parse_args_with(|input: syn::parse::ParseStream<'_>| {
            while !input.is_empty() {
                let key: Ident = input.parse()?;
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
    Ok(ts_type)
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
    content: Option<String>,
    untagged: bool,
    skip_serializing_if: bool,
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
                    }
                }
                Meta::Path(path) if path.is_ident("untagged") => {
                    out.untagged = true;
                }
                _ => {}
            }
        }
    }
    out
}

fn resolve_scopes(
    model_name: &Ident,
    opts: &PactumContainerOpts,
    referenced_scopes: &[String],
    krate: &Path,
) -> Vec<ResolvedScope> {
    let mut ordered_names = vec!["server".to_string(), "client".to_string()];
    for s in &opts.scopes {
        if !ordered_names.contains(&s.name) {
            ordered_names.push(s.name.clone());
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
            let cfg = opts.scopes.iter().find(|s| s.name == name);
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

fn cfg_attr_for_feature(feature: Option<&str>) -> TokenStream {
    match feature {
        Some(f) => quote! { #[cfg(feature = #f)] },
        None => TokenStream::new(),
    }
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

pub fn expand(input: DeriveInput, default_crate: &str) -> Result<TokenStream> {
    let opts = parse_pactum_container_opts(&input.attrs)?;
    let krate = match &opts.crate_path {
        Some(p) => p.clone(),
        None => syn::parse_str::<Path>(default_crate)?,
    };
    let name = &input.ident;
    let generics = &input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let constraints = parse_constraints(&input.attrs)?;
    let container_serde = parse_serde_attrs(&input.attrs);

    match &input.data {
        Data::Struct(data) => {
            let fields = collect_fields(&data.fields, container_serde.rename_all)?;
            let referenced = collect_referenced_scopes(&[&fields], &[&constraints]);
            let scopes = resolve_scopes(name, &opts, &referenced, &krate);
            let scope_feats = scope_feature_map(&scopes);

            validate_resolver_requirements(
                name,
                &opts,
                &scopes,
                &[&fields],
                &[&constraints],
            )?;

            let norm = normalize_fields(&fields, &krate);
            let validate = validate_fields_for_scope(&fields, &constraints, None, &krate)?;
            let schema = struct_schema(
                name,
                &fields,
                &constraints,
                &scope_feats,
                opts.ts_type.as_deref(),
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
                        pub struct #zst;
                    })
                })
                .collect();

            let mut scoped_impls = Vec::new();
            for sc in &scopes {
                let scope_ty = &sc.ty;
                let cfg = cfg_attr_for_feature(sc.feature.as_deref());
                let body = validate_fields_for_scope(
                    &fields,
                    &constraints,
                    Some((&sc.name, scope_ty)),
                    &krate,
                )?;
                scoped_impls.push(quote! {
                    #cfg
                    impl #impl_generics #krate::ScopedValidate<#scope_ty> for #name #ty_generics #where_clause {
                        fn validate_scoped_with(
                            &self,
                            ctx: &#krate::ValidationContext,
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
                quote! { () },
                opts.unscoped_resolver.as_deref(),
                None,
                &krate,
            )?);
            for sc in &scopes {
                async_impls.push(struct_async_impl(
                    name,
                    generics,
                    &fields,
                    &constraints,
                    Some(&sc.name),
                    sc.ty.clone(),
                    sc.resolver.as_deref(),
                    sc.feature.as_deref(),
                    &krate,
                )?);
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
            let mut is_command_enum = false;

            let mut all_fields_vecs: Vec<Vec<FieldInfo>> = Vec::new();
            let mut all_constraints_vecs: Vec<Vec<Constraint>> = Vec::new();

            for variant in &data.variants {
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
                        let fields = collect_fields(&variant.fields, variant_serde.rename_all)?;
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
                        let field_idents: Vec<_> = (0..fields.len())
                            .map(|i| format_ident!("__f{i}"))
                            .collect();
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
                all_fields_vecs.iter().map(|v| v.as_slice()).collect();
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
                let wire_vname = variant_serde
                    .rename
                    .unwrap_or_else(|| container_serde.rename_all.apply_variant(&vname.to_string()));
                let reply = parse_reply(&variant.attrs)?;
                if reply.is_some() {
                    is_command_enum = true;
                }

                match cv.kind {
                    VariantFieldsKind::Unit => {
                        norm_arms.push(quote! { Self::#vname => {} });
                        let v_inv_specs = constraint_spec_tokens(&cv.constraints, &scope_feats, &krate);
                        if let Some(reply_path) = reply {
                            let reply_name = reply_short_name(&reply_path);
                            reply_assertions.push(reply_assert_tokens(&reply_path, &krate));
                            command_specs.push(quote! {
                                #krate::CommandSpec {
                                    name: #wire_vname.to_string(),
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
                        let mut invariants = field_invariant_tokens(&cv.fields, &scope_feats, &krate)?;
                        invariants.extend(constraint_spec_tokens(&cv.constraints, &scope_feats, &krate));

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
                        let mut invariants = field_invariant_tokens(&cv.fields, &scope_feats, &krate)?;
                        invariants.extend(constraint_spec_tokens(&cv.constraints, &scope_feats, &krate));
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

            let build_validate_arms = |scope: Option<(&str, &TokenStream)>| -> Result<Vec<TokenStream>> {
                let mut arms = Vec::new();
                for cv in &compiled_variants {
                    let vname = &cv.vname;
                    let field_idents = &cv.field_idents;
                    match cv.kind {
                        VariantFieldsKind::Unit => {
                            let vc = variant_constraint_tokens(&cv.constraints, scope.map(|(s, _)| s), &krate)?;
                            arms.push(quote! { Self::#vname => { #vc } });
                        }
                        VariantFieldsKind::Named => {
                            let vb = validate_binding_fields_for_scope(&cv.fields, field_idents, scope, &krate)?;
                            let vc = variant_constraint_tokens(&cv.constraints, scope.map(|(s, _)| s), &krate)?;
                            arms.push(quote! {
                                Self::#vname { #(ref #field_idents),* } => {
                                    #vb
                                    #vc
                                }
                            });
                        }
                        VariantFieldsKind::Unnamed => {
                            let vb = validate_binding_fields_for_scope(&cv.fields, field_idents, scope, &krate)?;
                            let vc = variant_constraint_tokens(&cv.constraints, scope.map(|(s, _)| s), &krate)?;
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
            let constraint_checks = constraint_tokens(&constraints, None, &krate)?;

            let custom_zsts: Vec<_> = scopes
                .iter()
                .filter_map(|s| {
                    let zst = s.generated_zst.as_ref()?;
                    let cfg = cfg_attr_for_feature(s.feature.as_deref());
                    Some(quote! {
                        #cfg
                        #[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::marker::Copy, ::core::default::Default, ::core::cmp::PartialEq, ::core::cmp::Eq)]
                        pub struct #zst;
                    })
                })
                .collect();

            let mut scoped_impls = Vec::new();
            for sc in &scopes {
                let scope_ty = &sc.ty;
                let cfg = cfg_attr_for_feature(sc.feature.as_deref());
                let arms = build_validate_arms(Some((&sc.name, scope_ty)))?;
                let cc = constraint_tokens(&constraints, Some(&sc.name), &krate)?;
                scoped_impls.push(quote! {
                    #cfg
                    impl #impl_generics #krate::ScopedValidate<#scope_ty> for #name #ty_generics #where_clause {
                        fn validate_scoped_with(
                            &self,
                            ctx: &#krate::ValidationContext,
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
                quote! { () },
                opts.unscoped_resolver.as_deref(),
                None,
                &krate,
            )?);
            for sc in &scopes {
                async_impls.push(enum_async_impl(
                    name,
                    generics,
                    &enum_variant_inputs,
                    &constraints,
                    Some(&sc.name),
                    sc.ty.clone(),
                    sc.resolver.as_deref(),
                    sc.feature.as_deref(),
                    &krate,
                )?);
            }

            let enum_constraint_specs = constraint_spec_tokens(&constraints, &scope_feats, &krate);
            let tag_expr = match &container_serde.tag {
                Some(t) => quote! { ::core::option::Option::Some(#t.to_string()) },
                None => quote! { ::core::option::Option::None },
            };
            let content_expr = match &container_serde.content {
                Some(c) => quote! { ::core::option::Option::Some(#c.to_string()) },
                None => quote! { ::core::option::Option::None },
            };
            let untagged_lit = container_serde.untagged;
            let ts_type_expr = match &opts.ts_type {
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
                        __schema.content = #content_expr;
                        __schema.untagged = #untagged_lit;
                        __schema.ts_type = #ts_type_expr;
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
                            content: #content_expr,
                            untagged: #untagged_lit,
                            ts_type: #ts_type_expr,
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

                #(#scoped_impls)*
                #(#async_impls)*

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

#[derive(Clone)]
pub(crate) struct FieldInfo {
    pub ident: Option<Ident>,
    pub wire_name: String,
    pub ty: Type,
    pub skip_serializing_if: bool,
    pub ts_type: Option<String>,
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
enum AsyncConstraintKind {
    With(Expr),
    Resolve(Ident),
}

#[derive(Clone)]
struct Constraint {
    expr: Expr,
    code: String,
    field: String,
    reason: String,
    scope: Option<String>,
    async_kind: Option<AsyncConstraintKind>,
    always: bool,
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
                    skip_serializing_if: f_serde.skip_serializing_if,
                    ts_type: parse_pactum_field_opts(&f.attrs)?,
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
                skip_serializing_if: false,
                ts_type: parse_pactum_field_opts(&f.attrs)?,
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

fn is_async_check(c: &Check) -> bool {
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
                Expr::Path(p) => p.path.get_ident().map(|i| i.to_string()),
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
                Expr::Path(p) => p.path.get_ident().map(|i| i.to_string()),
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
                Expr::Path(p) => p.path.get_ident().map(|i| i.to_string()),
                _ => None,
            };
            if key.as_deref() == Some("always") {
                always = parse_bool_lit(&assign.right)?;
            } else {
                return Err(Error::new_spanned(assign, "async_rule(...) only accepts always = true|false"));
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
        let mut async_kind: Option<AsyncConstraintKind> = None;
        let mut code = "CONSTRAINT".to_string();
        let mut field = "body".to_string();
        let mut reason = "constraint failed".to_string();
        let mut scope: Option<String> = None;
        let mut always = false;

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
                        Expr::Path(path) => path.path.get_ident().map(|i| i.to_string()),
                        _ => None,
                    };
                    let Some(key) = key else {
                        return Err(Error::new_spanned(assign.left, "expected code/field/reason/scope/always"));
                    };
                    match key.as_str() {
                        "code" => {
                            code = lit_str(&assign.right)
                                .ok_or_else(|| Error::new_spanned(&assign.right, "expected string"))?;
                        }
                        "field" => {
                            field = lit_str(&assign.right)
                                .ok_or_else(|| Error::new_spanned(&assign.right, "expected string"))?;
                        }
                        "reason" => {
                            reason = lit_str(&assign.right)
                                .ok_or_else(|| Error::new_spanned(&assign.right, "expected string"))?;
                        }
                        "scope" => {
                            scope = Some(
                                lit_str(&assign.right)
                                    .ok_or_else(|| Error::new_spanned(&assign.right, "expected string"))?,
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
                    return Err(Error::new_spanned(other, "expected code/field/reason/scope/always assign"));
                }
            }
        }
        let expr = expr.ok_or_else(|| Error::new(attr.span(), "constraint needs an expression"))?;
        out.push(Constraint {
            expr,
            code,
            field,
            reason,
            scope,
            async_kind,
            always,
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

fn validate_fields_for_scope(
    fields: &[FieldInfo],
    constraints: &[Constraint],
    scope: Option<(&str, &TokenStream)>,
    krate: &Path,
) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for field in fields {
        let Some(ident) = &field.ident else { continue };
        stmts.push(validate_value_for_scope(
            quote! { self.#ident },
            &field.wire_name,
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

fn validate_binding_fields_for_scope(
    fields: &[FieldInfo],
    idents: &[Ident],
    scope: Option<(&str, &TokenStream)>,
    krate: &Path,
) -> Result<TokenStream> {
    let mut stmts = Vec::new();
    for (field, ident) in fields.iter().zip(idents) {
        stmts.push(validate_value_for_scope(
            quote! { #ident },
            &field.wire_name,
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
            Check::Scoped { scope, checks: inner } => {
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

fn async_checks_for_scope<'a>(checks: &'a [Check], scope_name: Option<&str>) -> Vec<&'a Check> {
    let mut out = Vec::new();
    for c in checks {
        match c {
            Check::Scoped { scope, checks: inner } => {
                if scope_name == Some(scope.as_str()) {
                    for ic in inner {
                        if matches!(
                            ic,
                            Check::Resolve { .. } | Check::AsyncWith { .. } | Check::AsyncRule { .. }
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

fn validate_resolver_requirements(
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

fn constraint_tokens(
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

fn variant_constraint_tokens(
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

struct EnumVariantAsyncInput<'a> {
    vname: &'a Ident,
    is_unit: bool,
    is_named: bool,
    fields: &'a [FieldInfo],
    field_idents: &'a [Ident],
    constraints: &'a [Constraint],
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
    scope_ty: &TokenStream,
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
                #ty: #krate::AsyncValidate<__PactumR, #scope_ty> + ::core::marker::Sync
            ));
        }
    }
    async_generics
}

fn field_async_stmts(
    field: &FieldInfo,
    access: TokenStream,
    already_ref: bool,
    scope_name: Option<&str>,
    scope_ty: &TokenStream,
    krate: &Path,
) -> TokenStream {
    let wire_name = &field.wire_name;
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
                    if scalar { quote! { *__v } } else { quote! { __v } }
                } else if already_ref {
                    if scalar { quote! { *#access } } else { quote! { #access } }
                } else if scalar {
                    quote! { #access }
                } else {
                    quote! { &#access }
                };
                (
                    *always,
                    quote! {
                        let __out = resolver.#method(#arg_expr).await;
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
                        let __out = (#func)(#arg_expr, resolver).await;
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
                        match #async_fn(#wire_name, #arg_expr, ctx, resolver).await {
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
                if !__issues.iter().any(|__i| __i.field == #wire_name) {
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
            match #krate::AsyncValidate::<__PactumR, #scope_ty>::validate_async_with(#nested_ref, ctx, resolver).await {
                ::core::result::Result::Ok(()) => {}
                ::core::result::Result::Err(#krate::AsyncValidationError::Host(__herr)) => {
                    return ::core::result::Result::Err(#krate::AsyncValidationError::Host(__herr));
                }
                ::core::result::Result::Err(#krate::AsyncValidationError::Issues(__inner)) => {
                    for __pi in #krate::prefix_nested(#wire_name, __inner) {
                        if !__issues.contains(&__pi) {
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
            AsyncConstraintKind::With(fn_expr) => quote! { (#fn_expr)(self, resolver).await },
            AsyncConstraintKind::Resolve(method) => quote! { resolver.#method(self).await },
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
        } else {
            stmts.push(quote! {
                if !__issues.iter().any(|__i| __i.field == #field) {
                    #body
                }
            });
        }
    }
    quote! { #(#stmts)* }
}

#[allow(clippy::too_many_arguments)]
fn struct_async_impl(
    name: &Ident,
    generics: &syn::Generics,
    fields: &[FieldInfo],
    constraints: &[Constraint],
    scope_name: Option<&str>,
    scope_ty: TokenStream,
    resolver_bounds: Option<&[syn::TypeParamBound]>,
    feature: Option<&str>,
    krate: &Path,
) -> Result<TokenStream> {
    let cfg = cfg_attr_for_feature(feature);
    let (_, ty_generics, _) = generics.split_for_impl();
    let sync_call = match scope_name {
        Some(_) => quote! { <Self as #krate::ScopedValidate<#scope_ty>>::validate_scoped_with(self, ctx) },
        None => quote! { <Self as #krate::Validate>::validate_with(self, ctx) },
    };

    let has_direct_async = fields
        .iter()
        .any(|f| !async_checks_for_scope(&f.checks, scope_name).is_empty())
        || constraints
            .iter()
            .any(|c| c.async_kind.is_some() && c.scope.as_deref() == scope_name);
    let nested_field_types: Vec<Type> = fields
        .iter()
        .filter(|f| has_async_nested_check(&f.checks))
        .map(|f| f.ty.clone())
        .collect();

    if !has_direct_async && nested_field_types.is_empty() {
        let async_generics = build_async_generics(generics, None, &[], &scope_ty, krate);
        let (async_impl_generics, _, async_where) = async_generics.split_for_impl();
        return Ok(quote! {
            #cfg
            #[cfg_attr(not(target_arch = "wasm32"), #krate::__async_trait::async_trait)]
            #[cfg_attr(target_arch = "wasm32", #krate::__async_trait::async_trait(?Send))]
            impl #async_impl_generics #krate::AsyncValidate<__PactumR, #scope_ty> for #name #ty_generics #async_where {
                async fn validate_async_with(
                    &self,
                    ctx: &#krate::ValidationContext,
                    _resolver: &__PactumR,
                ) -> ::core::result::Result<(), #krate::AsyncValidationError> {
                    #sync_call.map_err(#krate::AsyncValidationError::Issues)
                }
            }
        });
    }

    let async_generics = build_async_generics(
        generics,
        resolver_bounds,
        &nested_field_types,
        &scope_ty,
        krate,
    );
    let (async_impl_generics, _, async_where) = async_generics.split_for_impl();
    let field_stmts: Vec<_> = fields
        .iter()
        .filter_map(|f| {
            let ident = f.ident.as_ref()?;
            Some(field_async_stmts(
                f,
                quote! { self.#ident },
                false,
                scope_name,
                &scope_ty,
                krate,
            ))
        })
        .collect();
    let c_stmts = async_constraint_stmts(constraints, scope_name, krate);

    Ok(quote! {
        #cfg
        #[cfg_attr(not(target_arch = "wasm32"), #krate::__async_trait::async_trait)]
        #[cfg_attr(target_arch = "wasm32", #krate::__async_trait::async_trait(?Send))]
        impl #async_impl_generics #krate::AsyncValidate<__PactumR, #scope_ty> for #name #ty_generics #async_where {
            async fn validate_async_with(
                &self,
                ctx: &#krate::ValidationContext,
                resolver: &__PactumR,
            ) -> ::core::result::Result<(), #krate::AsyncValidationError> {
                let mut __issues: ::std::vec::Vec<#krate::FieldIssue> = match #sync_call {
                    ::core::result::Result::Ok(()) => ::std::vec::Vec::new(),
                    ::core::result::Result::Err(__es) => __es,
                };
                #(#field_stmts)*
                #c_stmts
                if __issues.is_empty() {
                    ::core::result::Result::Ok(())
                } else {
                    ::core::result::Result::Err(#krate::AsyncValidationError::Issues(__issues))
                }
            }
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn enum_async_impl(
    name: &Ident,
    generics: &syn::Generics,
    variants: &[EnumVariantAsyncInput<'_>],
    constraints: &[Constraint],
    scope_name: Option<&str>,
    scope_ty: TokenStream,
    resolver_bounds: Option<&[syn::TypeParamBound]>,
    feature: Option<&str>,
    krate: &Path,
) -> Result<TokenStream> {
    let cfg = cfg_attr_for_feature(feature);
    let (_, ty_generics, _) = generics.split_for_impl();
    let sync_call = match scope_name {
        Some(_) => quote! { <Self as #krate::ScopedValidate<#scope_ty>>::validate_scoped_with(self, ctx) },
        None => quote! { <Self as #krate::Validate>::validate_with(self, ctx) },
    };

    let has_direct_async = variants.iter().any(|v| {
        v.fields
            .iter()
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
            if has_async_nested_check(&f.checks) {
                nested_field_types.push(f.ty.clone());
            }
        }
    }

    if !has_direct_async && nested_field_types.is_empty() {
        let async_generics = build_async_generics(generics, None, &[], &scope_ty, krate);
        let (async_impl_generics, _, async_where) = async_generics.split_for_impl();
        return Ok(quote! {
            #cfg
            #[cfg_attr(not(target_arch = "wasm32"), #krate::__async_trait::async_trait)]
            #[cfg_attr(target_arch = "wasm32", #krate::__async_trait::async_trait(?Send))]
            impl #async_impl_generics #krate::AsyncValidate<__PactumR, #scope_ty> for #name #ty_generics #async_where {
                async fn validate_async_with(
                    &self,
                    ctx: &#krate::ValidationContext,
                    _resolver: &__PactumR,
                ) -> ::core::result::Result<(), #krate::AsyncValidationError> {
                    #sync_call.map_err(#krate::AsyncValidationError::Issues)
                }
            }
        });
    }

    let async_generics = build_async_generics(
        generics,
        resolver_bounds,
        &nested_field_types,
        &scope_ty,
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
                    quote! { #ident },
                    true,
                    scope_name,
                    &scope_ty,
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

    let c_stmts = async_constraint_stmts(constraints, scope_name, krate);
    Ok(quote! {
        #cfg
        #[cfg_attr(not(target_arch = "wasm32"), #krate::__async_trait::async_trait)]
        #[cfg_attr(target_arch = "wasm32", #krate::__async_trait::async_trait(?Send))]
        impl #async_impl_generics #krate::AsyncValidate<__PactumR, #scope_ty> for #name #ty_generics #async_where {
            async fn validate_async_with(
                &self,
                ctx: &#krate::ValidationContext,
                resolver: &__PactumR,
            ) -> ::core::result::Result<(), #krate::AsyncValidationError> {
                let mut __issues: ::std::vec::Vec<#krate::FieldIssue> = match #sync_call {
                    ::core::result::Result::Ok(()) => ::std::vec::Vec::new(),
                    ::core::result::Result::Err(__es) => __es,
                };
                match self {
                    #(#arms),*
                }
                #c_stmts
                if __issues.is_empty() {
                    ::core::result::Result::Ok(())
                } else {
                    ::core::result::Result::Err(#krate::AsyncValidationError::Issues(__issues))
                }
            }
        }
    })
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

fn feature_for_scope<'a>(scope: Option<&str>, scope_feats: &'a [(String, Option<String>)]) -> Option<&'a str> {
    let s = scope?;
    scope_feats
        .iter()
        .find(|(name, _)| name == s)
        .and_then(|(_, f)| f.as_deref())
}

fn constraint_spec_tokens(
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
            let scope_expr = match &c.scope {
                Some(s) => quote! { ::core::option::Option::Some(#s.to_string()) },
                None => quote! { ::core::option::Option::None },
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

fn struct_schema(
    name: &Ident,
    fields: &[FieldInfo],
    constraints: &[Constraint],
    scope_feats: &[(String, Option<String>)],
    ts_type: Option<&str>,
    krate: &Path,
) -> Result<TokenStream> {
    let field_schemas = field_schema_tokens(fields, scope_feats, krate)?;
    let field_invariants = field_invariant_tokens(fields, scope_feats, krate)?;
    let constraint_specs = constraint_spec_tokens(constraints, scope_feats, krate);
    let ts_type_expr = match ts_type {
        Some(t) => quote! { ::core::option::Option::Some(#t.to_string()) },
        None => quote! { ::core::option::Option::None },
    };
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
                content: ::core::option::Option::None,
                untagged: false,
                ts_type: #ts_type_expr,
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

fn field_schema_tokens(
    fields: &[FieldInfo],
    scope_feats: &[(String, Option<String>)],
    krate: &Path,
) -> Result<Vec<TokenStream>> {
    let mut out = Vec::new();
    for field in fields {
        let name = &field.wire_name;
        let type_name = type_name_string(&field.ty);
        let optional = is_option(&field.ty) || field.skip_serializing_if;
        let norms_expr = normalizer_vec_expr(&field.norms, &field.checks, krate);
        let inv_expr = invariant_vec_expr_with_scopes(quote! { #name }, &field.checks, scope_feats, krate);
        let items_expr = sub_schema_expr(
            field.checks.iter().find_map(|c| match c {
                Check::Each { norms, checks } => Some((norms.as_slice(), checks.as_slice())),
                _ => None,
            }),
            &format!("{name}[]"),
            "item",
            scope_feats,
            krate,
        );
        let keys_expr = sub_schema_expr(
            field.checks.iter().find_map(|c| match c {
                Check::Keys { checks } => Some((&[][..], checks.as_slice())),
                _ => None,
            }),
            &format!("{name}.key"),
            "String",
            scope_feats,
            krate,
        );
        let values_expr = sub_schema_expr(
            field.checks.iter().find_map(|c| match c {
                Check::Values { norms, checks } => Some((norms.as_slice(), checks.as_slice())),
                _ => None,
            }),
            &format!("{name}.value"),
            "value",
            scope_feats,
            krate,
        );
        let ts_type_expr = match field.ts_type.as_deref() {
            Some(t) => quote! { ::core::option::Option::Some(#t.to_string()) },
            None => quote! { ::core::option::Option::None },
        };
        out.push(quote! {
            #krate::FieldSchema {
                name: #name.to_string(),
                type_name: #type_name.to_string(),
                optional: #optional,
                ts_type: #ts_type_expr,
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

fn field_invariant_tokens(
    fields: &[FieldInfo],
    scope_feats: &[(String, Option<String>)],
    krate: &Path,
) -> Result<Vec<TokenStream>> {
    let mut out = Vec::new();
    for field in fields {
        let name = &field.wire_name;
        let inv_expr = invariant_vec_expr_with_scopes(quote! { #name }, &field.checks, scope_feats, krate);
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
            field_expr.clone(),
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

fn one_check_spec_stmt(
    field_expr: TokenStream,
    check: &Check,
    scope: Option<&str>,
    scope_feats: &[(String, Option<String>)],
    krate: &Path,
) -> TokenStream {
    let scope_expr = match scope {
        Some(s) => quote! { ::core::option::Option::Some(#s.to_string()) },
        None => quote! { ::core::option::Option::None },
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
                #cfg
                {
                    let __f = #field_expr;
                    let __branches = vec![#(#branch_exprs),*];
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
            let inner_vec = invariant_vec_expr(quote! { __f }, std::slice::from_ref(inner), krate);
            quote! {
                #cfg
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
                        scope: #scope_expr,
                    });
                }
            }
        }
        Check::Nested => push_one("NESTED", "nested", "nested".into()),
        Check::AsyncNested => push_one("ASYNC_NESTED", "async_nested", "async_nested".into()),
        Check::BoolIsTrue => push_one("BOOL_NOT_TRUE", "bool", "is_true".into()),
        Check::Rule(path) => {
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
        Check::AsyncRule { path, .. } => {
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
        Check::AsyncWith {
            code, reason, ..
        } => push_one(code, "async_check", reason.clone()),
        Check::Scoped {
            scope: inner_scope,
            checks: inner_checks,
        } => {
            let mut s = TokenStream::new();
            for ic in inner_checks {
                s.extend(one_check_spec_stmt(
                    field_expr.clone(),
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
