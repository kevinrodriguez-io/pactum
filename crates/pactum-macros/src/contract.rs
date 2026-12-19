use std::collections::HashSet;

use heck::{ToLowerCamelCase, ToUpperCamelCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{bracketed, parenthesized, Attribute, Expr, Ident, LitInt, LitStr, Path, Result, Token};

struct ContractInput {
    name: LitStr,
    version: Option<Expr>,
    ops_mod: Option<Ident>,
    commands: Vec<Path>,
    events: Vec<Path>,
    operations: Vec<OpDef>,
    models: Vec<Path>,
}

enum OpResponse {
    Model(Path),
    Unit,
}

struct OpDef {
    cfg_attrs: Vec<Attribute>,
    name: Ident,
    body: Option<Path>,
    response: OpResponse,
    method: Option<Ident>,
    path: Option<LitStr>,
    status: Option<u16>,
    path_params: Option<Path>,
    query: Option<Path>,
    headers: Option<Path>,
    errors: Vec<u16>,
    doc: Option<String>,
    deprecated: bool,
}

impl Parse for ContractInput {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut name: Option<LitStr> = None;
        let mut version: Option<Expr> = None;
        let mut ops_mod: Option<Ident> = None;
        let mut commands = Vec::new();
        let mut events = Vec::new();
        let mut operations = Vec::new();
        let mut models = Vec::new();

        while !input.is_empty() {
            let key: Ident = input.parse()?;
            input.parse::<Token![:]>()?;
            match key.unraw().to_string().as_str() {
                "name" => {
                    if name.is_some() {
                        return Err(syn::Error::new(
                            key.span(),
                            "duplicate `name` field in contract!",
                        ));
                    }
                    name = Some(input.parse()?);
                }
                "version" => {
                    if version.is_some() {
                        return Err(syn::Error::new(
                            key.span(),
                            "duplicate `version` field in contract!",
                        ));
                    }
                    version = Some(input.parse()?);
                }
                "ops_mod" => {
                    if ops_mod.is_some() {
                        return Err(syn::Error::new(
                            key.span(),
                            "duplicate `ops_mod` field in contract!",
                        ));
                    }
                    ops_mod = Some(input.parse()?);
                }
                "commands" => {
                    let content;
                    bracketed!(content in input);
                    let list = Punctuated::<Path, Token![,]>::parse_terminated(&content)?;
                    commands.extend(list);
                }
                "events" => {
                    let content;
                    bracketed!(content in input);
                    let list = Punctuated::<Path, Token![,]>::parse_terminated(&content)?;
                    events.extend(list);
                }
                "models" => {
                    let content;
                    bracketed!(content in input);
                    let list = Punctuated::<Path, Token![,]>::parse_terminated(&content)?;
                    models.extend(list);
                }
                "operations" => {
                    let content;
                    bracketed!(content in input);
                    let list = Punctuated::<OpDef, Token![,]>::parse_terminated(&content)?;
                    operations.extend(list);
                }
                other => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!("unknown contract! field `{other}`"),
                    ))
                }
            }
            let _ = input.parse::<Option<Token![,]>>()?;
        }

        let name = name.ok_or_else(|| {
            syn::Error::new(
                proc_macro2::Span::call_site(),
                "contract! requires `name: \"...\"`",
            )
        })?;
        Ok(Self {
            name,
            version,
            ops_mod,
            commands,
            events,
            operations,
            models,
        })
    }
}

const VALID_HTTP_METHODS: &[&str] = &[
    "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", "TRACE",
];

impl Parse for OpDef {
    #[allow(clippy::too_many_lines)]
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let cfg_attrs: Vec<Attribute> = attrs
            .iter()
            .filter(|a| a.path().is_ident("cfg"))
            .cloned()
            .collect();
        let doc = pactum_syntax::extract_doc(&attrs);
        let deprecated = pactum_syntax::is_deprecated(&attrs);
        let name: Ident = input.parse()?;
        let body = if input.peek(syn::token::Paren) {
            let content;
            parenthesized!(content in input);
            if content.is_empty() {
                None
            } else {
                Some(content.parse::<Path>()?)
            }
        } else {
            None
        };
        input.parse::<Token![->]>()?;
        let response = if input.peek(syn::token::Paren) {
            let content;
            parenthesized!(content in input);
            if !content.is_empty() {
                return Err(syn::Error::new(
                    content.span(),
                    "expected `()` or a response model path after `->`",
                ));
            }
            OpResponse::Unit
        } else {
            OpResponse::Model(input.parse()?)
        };
        let (method, path, status) = if input.peek(Token![@]) {
            input.parse::<Token![@]>()?;
            let method: Ident = input.parse()?;
            let m_upper = method.unraw().to_string().to_ascii_uppercase();
            if !VALID_HTTP_METHODS.contains(&m_upper.as_str()) {
                return Err(syn::Error::new(
                    method.span(),
                    format!(
                        "unsupported HTTP method `{method}` (expected one of {VALID_HTTP_METHODS:?})"
                    ),
                ));
            }
            let path: LitStr = input.parse()?;
            let status = if input.peek(Token![=]) {
                input.parse::<Token![=]>()?;
                let lit: LitInt = input.parse()?;
                let code = lit.base10_parse::<u16>()?;
                if !(100..=599).contains(&code) {
                    return Err(syn::Error::new(
                        lit.span(),
                        format!("operation HTTP status `{code}` must be in 100..=599"),
                    ));
                }
                Some(code)
            } else {
                None
            };
            (Some(method), Some(path), status)
        } else {
            (None, None, None)
        };
        let mut path_params: Option<Path> = None;
        let mut query: Option<Path> = None;
        let mut headers: Option<Path> = None;
        let mut errors: Vec<u16> = Vec::new();
        let mut saw_errors = false;

        while input.peek(Ident) {
            let kw: Ident = input.parse()?;
            match kw.unraw().to_string().as_str() {
                "params" | "path_params" => {
                    if path_params.is_some() {
                        return Err(syn::Error::new(
                            kw.span(),
                            "duplicate `params` clause on operation",
                        ));
                    }
                    path_params = Some(input.parse()?);
                }
                "query" => {
                    if query.is_some() {
                        return Err(syn::Error::new(
                            kw.span(),
                            "duplicate `query` clause on operation",
                        ));
                    }
                    query = Some(input.parse()?);
                }
                "headers" => {
                    if headers.is_some() {
                        return Err(syn::Error::new(
                            kw.span(),
                            "duplicate `headers` clause on operation",
                        ));
                    }
                    headers = Some(input.parse()?);
                }
                "errors" => {
                    if saw_errors {
                        return Err(syn::Error::new(
                            kw.span(),
                            "duplicate `errors` clause on operation",
                        ));
                    }
                    saw_errors = true;
                    let content;
                    bracketed!(content in input);
                    let list = Punctuated::<LitInt, Token![,]>::parse_terminated(&content)?;
                    for lit in list {
                        let code = lit.base10_parse::<u16>()?;
                        if !(400..=599).contains(&code) {
                            return Err(syn::Error::new(
                                lit.span(),
                                format!("operation error status `{code}` must be in 400..=599"),
                            ));
                        }
                        if !errors.contains(&code) {
                            errors.push(code);
                        }
                    }
                }
                other => {
                    return Err(syn::Error::new(
                        kw.span(),
                        format!(
                            "unknown operation clause `{other}` (expected params, query, headers, or errors)"
                        ),
                    ));
                }
            }
        }
        Ok(Self {
            cfg_attrs,
            name,
            body,
            response,
            method,
            path,
            status,
            path_params,
            query,
            headers,
            errors,
            doc,
            deprecated,
        })
    }
}

#[derive(Clone)]
enum CompileSeg {
    Static(String),
    Param(String),
    Wildcard(String),
}

fn parse_compile_time_path(lit: &LitStr) -> Result<Vec<CompileSeg>> {
    let raw = lit.value();
    if !raw.starts_with('/') {
        return Err(syn::Error::new(
            lit.span(),
            format!("route path `{raw}` must start with `/`"),
        ));
    }
    if raw.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(syn::Error::new(
            lit.span(),
            format!("route path `{raw}` must not contain whitespace or control characters"),
        ));
    }
    if raw.contains(['#', '\\']) {
        return Err(syn::Error::new(
            lit.span(),
            format!("route path `{raw}` must not contain `#` or `\\`"),
        ));
    }
    if raw == "/" {
        return Ok(Vec::new());
    }

    let parts: Vec<&str> = raw[1..].split('/').collect();
    let total = parts.len();
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::with_capacity(total);

    for (idx, part) in parts.into_iter().enumerate() {
        if part.is_empty() {
            return Err(syn::Error::new(
                lit.span(),
                format!("route path `{raw}` contains an empty segment"),
            ));
        }
        let seg = classify_compile_seg(part, &raw, lit)?;
        let maybe_name = match &seg {
            CompileSeg::Static(_) => None,
            CompileSeg::Param(n) => Some(n.as_str()),
            CompileSeg::Wildcard(n) => {
                if idx + 1 != total {
                    return Err(syn::Error::new(
                        lit.span(),
                        format!("wildcard segment `{part}` in `{raw}` must be the final segment"),
                    ));
                }
                Some(n.as_str())
            }
        };
        if let Some(name) = maybe_name {
            if name.is_empty()
                || name.as_bytes()[0].is_ascii_digit()
                || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                return Err(syn::Error::new(
                    lit.span(),
                    format!(
                        "invalid path parameter `{name}` in `{raw}` (use [A-Za-z_][A-Za-z0-9_]*)"
                    ),
                ));
            }
            if seen.iter().any(|s| s == name) {
                return Err(syn::Error::new(
                    lit.span(),
                    format!("duplicate path parameter `{name}` in `{raw}`"),
                ));
            }
            seen.push(name.to_string());
        }
        out.push(seg);
    }

    Ok(out)
}

fn classify_compile_seg(part: &str, raw: &str, lit: &LitStr) -> Result<CompileSeg> {
    if let Some(inner) = part.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
        if let Some(name) = inner.strip_prefix('*') {
            return Ok(CompileSeg::Wildcard(name.to_string()));
        }
        if let Some(name) = inner.strip_suffix("...") {
            return Ok(CompileSeg::Wildcard(name.to_string()));
        }
        if let Some(name) = inner.strip_suffix(":path") {
            return Ok(CompileSeg::Wildcard(name.to_string()));
        }
        if inner.contains(['*', ':', '{', '}', '.']) {
            return Err(syn::Error::new(
                lit.span(),
                format!("unsupported path placeholder `{{{inner}}}` in `{raw}`"),
            ));
        }
        return Ok(CompileSeg::Param(inner.to_string()));
    }
    if part.contains(['{', '}']) {
        return Err(syn::Error::new(
            lit.span(),
            format!("malformed braces in segment `{part}` of `{raw}`"),
        ));
    }
    if let Some(name) = part.strip_prefix('*') {
        if name.is_empty() {
            return Err(syn::Error::new(
                lit.span(),
                format!("wildcard `*` in `{raw}` must be named (for example `{{*path}}`)"),
            ));
        }
        return Ok(CompileSeg::Wildcard(name.to_string()));
    }
    if let Some(name) = part.strip_prefix(':') {
        return Ok(CompileSeg::Param(name.to_string()));
    }
    if part == "." || part == ".." {
        return Err(syn::Error::new(
            lit.span(),
            format!("dot traversal segment `{part}` is not allowed in `{raw}`"),
        ));
    }
    if part.contains(['*', ':', '?', '<', '>']) {
        return Err(syn::Error::new(
            lit.span(),
            format!("unsupported router metacharacter in segment `{part}` of `{raw}`"),
        ));
    }
    Ok(CompileSeg::Static(part.to_string()))
}

fn render_compile_segs(segs: &[CompileSeg], mode: &str) -> String {
    if segs.is_empty() {
        return "/".to_string();
    }
    let mut out = String::new();
    for seg in segs {
        out.push('/');
        match seg {
            CompileSeg::Static(s) => out.push_str(s),
            CompileSeg::Param(n) => {
                if mode == "colon_star" {
                    out.push(':');
                    out.push_str(n);
                } else {
                    out.push('{');
                    out.push_str(n);
                    out.push('}');
                }
            }
            CompileSeg::Wildcard(n) => match mode {
                "brace_dots" => {
                    out.push('{');
                    out.push_str(n);
                    out.push_str("...}");
                }
                "colon_star" => {
                    out.push('*');
                    out.push_str(n);
                }
                _ => {
                    out.push_str("{*");
                    out.push_str(n);
                    out.push('}');
                }
            },
        }
    }
    out
}

fn is_builtin_scalar_path(p: &Path) -> bool {
    p.segments.len() == 1
        && matches!(
            p.segments[0].ident.unraw().to_string().as_str(),
            "String"
                | "str"
                | "bool"
                | "char"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "i128"
                | "isize"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "u128"
                | "usize"
                | "f32"
                | "f64"
        )
}

#[allow(clippy::too_many_lines)]
pub fn expand(input: TokenStream) -> Result<TokenStream> {
    let spec: ContractInput = syn::parse2(input)?;
    let name = &spec.name;
    let version = spec
        .version
        .unwrap_or_else(|| syn::parse_quote!(env!("CARGO_PKG_VERSION")));

    let mut seen_op_names = HashSet::new();
    for op in &spec.operations {
        let op_str = op.name.unraw().to_string();
        if op.cfg_attrs.is_empty() && !seen_op_names.insert(op_str.clone()) {
            return Err(syn::Error::new(
                op.name.span(),
                format!("duplicate operation `{op_str}` in contract!"),
            ));
        }
    }

    let mut seen_models = HashSet::new();
    let mut all_model_paths: Vec<Path> = Vec::new();
    let mut push_model = |p: Path| {
        if is_builtin_scalar_path(&p) {
            return;
        }
        let key = quote!(#p).to_string().replace(' ', "");
        if seen_models.insert(key) {
            all_model_paths.push(p);
        }
    };

    for p in &spec.commands {
        push_model(p.clone());
    }
    for p in &spec.events {
        push_model(p.clone());
    }
    for op in &spec.operations {
        if !op.cfg_attrs.is_empty() {
            continue;
        }
        if let Some(b) = &op.body {
            push_model(b.clone());
        }
        if let Some(p) = &op.path_params {
            push_model(p.clone());
        }
        if let Some(q) = &op.query {
            push_model(q.clone());
        }
        if let Some(h) = &op.headers {
            push_model(h.clone());
        }
        if let OpResponse::Model(r) = &op.response {
            push_model(r.clone());
        }
    }
    for p in &spec.models {
        push_model(p.clone());
    }

    let command_extends: Vec<_> = spec
        .commands
        .iter()
        .map(|p| {
            quote! {
                __commands.extend(<#p as ::pactum::DescribeModel>::model_schema().commands);
            }
        })
        .collect();

    let event_extends: Vec<_> = spec
        .events
        .iter()
        .map(|p| {
            quote! {
                let __ev_schema = <#p as ::pactum::DescribeModel>::model_schema();
                for __v in __ev_schema.variants {
                    __events.push(__v.name);
                }
            }
        })
        .collect();

    let short_name = |p: &Path| {
        p.segments
            .last()
            .map(|s| s.ident.unraw().to_string())
            .unwrap_or_default()
    };

    let op_push_stmts: Vec<_> = spec
        .operations
        .iter()
        .map(|op| -> Result<TokenStream> {
            let cfgs = &op.cfg_attrs;
            let op_name = op.name.unraw().to_string();
            let body_expr = if let Some(b) = &op.body {
                let short = short_name(b);
                quote! { ::core::option::Option::Some(#short.to_string()) }
            } else {
                quote! { ::core::option::Option::None }
            };
            let resp_short = match &op.response {
                OpResponse::Model(r) => short_name(r),
                OpResponse::Unit => "()".to_string(),
            };
            let route_chain = if let (Some(m), Some(p)) = (&op.method, &op.path) {
                let segs = parse_compile_time_path(p)?;
                let canon_path = render_compile_segs(&segs, "brace_star");
                let m_str = m.unraw().to_string().to_ascii_uppercase();
                let st_expr = if let Some(code) = op.status {
                    quote! { ::core::option::Option::Some(#code) }
                } else {
                    quote! { ::core::option::Option::None }
                };
                quote! { .with_route(#m_str, #canon_path, #st_expr) }
            } else {
                quote! {}
            };
            let params_chain = match &op.path_params {
                Some(p) => {
                    let s = short_name(p);
                    quote! { .with_path_params(#s) }
                }
                None => quote! {},
            };
            let query_chain = match &op.query {
                Some(q) => {
                    let s = short_name(q);
                    quote! { .with_query(#s) }
                }
                None => quote! {},
            };
            let headers_chain = match &op.headers {
                Some(h) => {
                    let s = short_name(h);
                    quote! { .with_headers(#s) }
                }
                None => quote! {},
            };
            let errors_chain = if op.errors.is_empty() {
                quote! {}
            } else {
                let codes = &op.errors;
                quote! { .with_errors(::std::vec![#(#codes),*]) }
            };
            let doc_chain = match &op.doc {
                Some(d) => quote! { .with_doc(#d) },
                None => quote! {},
            };
            let deprecated_chain = if op.deprecated {
                quote! { .with_deprecated(true) }
            } else {
                quote! {}
            };
            Ok(quote! {
                #(#cfgs)*
                __ops.push(
                    ::pactum::OperationSpec::new(#op_name, #body_expr, #resp_short)
                        #route_chain
                        #params_chain
                        #query_chain
                        #headers_chain
                        #errors_chain
                        #doc_chain
                        #deprecated_chain
                );
            })
        })
        .collect::<Result<Vec<_>>>()?;

    let mut cfg_model_pushes = Vec::new();
    for op in &spec.operations {
        if op.cfg_attrs.is_empty() {
            continue;
        }
        let cfgs = &op.cfg_attrs;
        let mut op_models = Vec::new();
        if let Some(b) = &op.body {
            if !is_builtin_scalar_path(b) {
                op_models.push(b.clone());
            }
        }
        if let Some(p) = &op.path_params {
            if !is_builtin_scalar_path(p) {
                op_models.push(p.clone());
            }
        }
        if let Some(q) = &op.query {
            if !is_builtin_scalar_path(q) {
                op_models.push(q.clone());
            }
        }
        if let Some(h) = &op.headers {
            if !is_builtin_scalar_path(h) {
                op_models.push(h.clone());
            }
        }
        if let OpResponse::Model(r) = &op.response {
            if !is_builtin_scalar_path(r) {
                op_models.push(r.clone());
            }
        }
        for mp in op_models {
            cfg_model_pushes.push(quote! {
                #(#cfgs)*
                {
                    let __ms = <#mp as ::pactum::DescribeModel>::model_schema();
                    if !__models.iter().any(|m: &::pactum::ModelSchema| m.name == __ms.name) {
                        __models.push(__ms);
                    }
                }
            });
        }
    }

    let model_schemas: Vec<_> = all_model_paths
        .iter()
        .map(|p| {
            quote! { <#p as ::pactum::DescribeModel>::model_schema() }
        })
        .collect();

    let mut variant_defs = Vec::new();
    let mut all_refs = Vec::new();
    let mut route_arms = Vec::new();
    let mut napi_match_arms = Vec::new();
    let mut op_struct_defs = Vec::new();
    let mut op_impl_defs = Vec::new();
    let mut seen_op_pascals = HashSet::new();
    let ops_mod_ident = spec.ops_mod.unwrap_or_else(|| format_ident!("ops"));

    for op in &spec.operations {
        if let (Some(m), Some(p)) = (&op.method, &op.path) {
            let cfgs = &op.cfg_attrs;
            let segs = parse_compile_time_path(p)?;
            let canon_brace_star = render_compile_segs(&segs, "brace_star");
            let go_path = render_compile_segs(&segs, "brace_dots");
            let colon_path = render_compile_segs(&segs, "colon_star");
            let op_name = op.name.unraw().to_string();
            let op_pascal = op_name.to_upper_camel_case();
            if op_pascal.is_empty() {
                return Err(syn::Error::new(
                    op.name.span(),
                    format!("operation name `{op_name}` must contain at least one alphanumeric character"),
                ));
            }
            if op_pascal == "Self" {
                return Err(syn::Error::new(
                    op.name.span(),
                    format!("operation name `{op_name}` produces reserved Rust identifier `Self`"),
                ));
            }
            if cfgs.is_empty() && !seen_op_pascals.insert(op_pascal.clone()) {
                return Err(syn::Error::new(
                    op.name.span(),
                    format!(
                        "operation `{op_name}` collides with another operation's PascalCase type name `{op_pascal}`"
                    ),
                ));
            }
            let op_camel = op_name.to_lower_camel_case();
            let variant_ident = format_ident!("{op_pascal}");
            let m_str = m.unraw().to_string().to_ascii_uppercase();
            let pattern_str = format!("{m_str} {go_path}");
            let status_code = op.status.unwrap_or(200);
            let seg_tokens: Vec<_> = segs
                .iter()
                .map(|seg| match seg {
                    CompileSeg::Static(s) => quote! { ::pactum::PathSegmentMeta::Static(#s) },
                    CompileSeg::Param(n) => quote! { ::pactum::PathSegmentMeta::Param(#n) },
                    CompileSeg::Wildcard(n) => quote! { ::pactum::PathSegmentMeta::Wildcard(#n) },
                })
                .collect();

            variant_defs.push(quote! {
                #(#cfgs)*
                #variant_ident
            });
            all_refs.push(quote! {
                #(#cfgs)*
                Self::#variant_ident
            });
            route_arms.push(quote! {
                #(#cfgs)*
                Self::#variant_ident => ::pactum::RouteMeta {
                    name: #op_name,
                    method: #m_str,
                    path: #canon_brace_star,
                    pattern: #pattern_str,
                    status: #status_code,
                    colon_path: #colon_path,
                    segments: &[#(#seg_tokens),*],
                }
            });

            // Deduplicate match patterns so single-word ops (e.g. `health` where op_name == op_camel)
            // never emit `unreachable_patterns` compiler warnings under `feature = "napi"`.
            let mut aliases = Vec::with_capacity(3);
            for candidate in [&op_name, &op_pascal, &op_camel] {
                if !aliases.contains(&candidate) {
                    aliases.push(candidate);
                }
            }
            napi_match_arms.push(quote! {
                #(#cfgs)*
                #(#aliases)|* => super::Endpoint::#variant_ident
            });

            let body_ty = match &op.body {
                Some(b) => quote! { #b },
                None => quote! { () },
            };
            let params_ty = match &op.path_params {
                Some(p) => quote! { #p },
                None => quote! { () },
            };
            let query_ty = match &op.query {
                Some(q) => quote! { #q },
                None => quote! { () },
            };
            let headers_ty = match &op.headers {
                Some(h) => quote! { #h },
                None => quote! { () },
            };
            let response_ty = match &op.response {
                OpResponse::Model(r) => quote! { #r },
                OpResponse::Unit => quote! { () },
            };
            let doc_attr = op.doc.as_deref().map(|d| quote! { #[doc = #d] });
            let deprecated_attr = op.deprecated.then(|| quote! { #[deprecated] });
            op_struct_defs.push(quote! {
                #(#cfgs)*
                #doc_attr
                #deprecated_attr
                #[derive(
                    ::core::fmt::Debug,
                    ::core::clone::Clone,
                    ::core::marker::Copy,
                    ::core::default::Default,
                    ::core::cmp::PartialEq,
                    ::core::cmp::Eq,
                )]
                pub struct #variant_ident;
            });
            op_impl_defs.push(quote! {
                #[allow(unexpected_cfgs, deprecated)]
                #(#cfgs)*
                impl ::pactum::Operation for #ops_mod_ident::#variant_ident {
                    type Body = #body_ty;
                    type Params = #params_ty;
                    type Query = #query_ty;
                    type Headers = #headers_ty;
                    type Response = #response_ty;
                    const ROUTE: ::pactum::RouteMeta = Endpoint::#variant_ident.route();
                }
            });
        }
    }

    let ops_mod_tokens = if op_struct_defs.is_empty() {
        quote! {}
    } else {
        quote! {
            #[allow(unexpected_cfgs)]
            pub mod #ops_mod_ident {
                #(#op_struct_defs)*
            }

            #(#op_impl_defs)*
        }
    };

    let endpoint_tokens = if variant_defs.is_empty() {
        quote! {}
    } else {
        quote! {
            #[allow(unexpected_cfgs)]
            #[derive(
                ::core::fmt::Debug,
                ::core::clone::Clone,
                ::core::marker::Copy,
                ::core::cmp::PartialEq,
                ::core::cmp::Eq,
                ::core::hash::Hash,
                ::pactum::__serde::Serialize,
                ::pactum::__serde::Deserialize,
            )]
            #[serde(crate = "::pactum::__serde")]
            #[cfg_attr(feature = "uniffi", derive(::uniffi::Enum))]
            pub enum Endpoint {
                #(#variant_defs),*
            }

            impl Endpoint {
                pub const ALL: &'static [Self] = &[#(#all_refs),*];

                #[must_use]
                pub const fn route(self) -> ::pactum::RouteMeta {
                    match self {
                        #(#route_arms),*
                    }
                }

                #[must_use]
                pub const fn name(self) -> &'static str {
                    self.route().name
                }

                #[must_use]
                pub const fn method(self) -> &'static str {
                    self.route().method
                }

                #[must_use]
                pub const fn path(self) -> &'static str {
                    self.route().path
                }

                #[must_use]
                pub const fn pattern(self) -> &'static str {
                    self.route().pattern
                }

                #[must_use]
                pub const fn status(self) -> u16 {
                    self.route().status
                }

                #[must_use]
                pub const fn colon_path(self) -> &'static str {
                    self.route().colon_path
                }

                #[must_use]
                pub const fn segments(self) -> &'static [::pactum::PathSegmentMeta] {
                    self.route().segments
                }

                #[must_use]
                pub fn path_with(self, style: ::pactum::PathStyle) -> ::std::string::String {
                    ::pactum::render_segments(self.segments(), style)
                }

                #[must_use]
                pub fn pattern_with(self, style: ::pactum::PathStyle) -> ::std::string::String {
                    ::std::format!("{} {}", self.method(), self.path_with(style))
                }

                pub fn format_path<S: ::core::convert::AsRef<str>>(
                    self,
                    args: &[S],
                ) -> ::core::result::Result<::std::string::String, ::pactum::Error> {
                    ::pactum::format_segments(self.segments(), args)
                }
            }
        }
    };

    let endpoint_host_tokens = if variant_defs.is_empty() {
        quote! {}
    } else {
        quote! {
            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn route_of(endpoint: Endpoint) -> crate::PactumRoute {
                crate::PactumRoute::from(endpoint.route())
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn route_with(endpoint: Endpoint, style: crate::PactumPathStyle) -> crate::PactumRoute {
                crate::PactumRoute::from_meta_styled(
                    endpoint.route(),
                    ::core::option::Option::Some(style.into()),
                )
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn format_path(
                endpoint: Endpoint,
                args: ::std::vec::Vec<::std::string::String>,
            ) -> ::core::result::Result<::std::string::String, crate::PactumBindError> {
                ::core::result::Result::Ok(endpoint.format_path(&args)?)
            }
        }
    };

    let endpoint_napi_tokens = if variant_defs.is_empty() || !cfg!(feature = "json") {
        quote! {}
    } else {
        quote! {
            #[cfg(feature = "napi")]
            fn parse_napi_endpoint(endpoint: &str) -> ::napi::Result<super::Endpoint> {
                match endpoint {
                    #(#napi_match_arms,)*
                    other => ::core::result::Result::Err(::napi::Error::from_reason(
                        ::std::format!("unknown endpoint `{other}`"),
                    )),
                }
            }

            #[cfg(feature = "napi")]
            fn parse_napi_path_style(style: &str) -> ::napi::Result<::pactum::PathStyle> {
                match style {
                    "brace" | "Brace" => ::core::result::Result::Ok(::pactum::PathStyle::Brace),
                    "braceStar" | "BraceStar" => ::core::result::Result::Ok(::pactum::PathStyle::BraceStar),
                    "braceDots" | "BraceDots" => ::core::result::Result::Ok(::pactum::PathStyle::BraceDots),
                    "bracePath" | "BracePath" => ::core::result::Result::Ok(::pactum::PathStyle::BracePath),
                    "colonStar" | "ColonStar" => ::core::result::Result::Ok(::pactum::PathStyle::ColonStar),
                    "colonWildcard" | "ColonWildcard" => ::core::result::Result::Ok(::pactum::PathStyle::ColonWildcard),
                    "angle" | "Angle" => ::core::result::Result::Ok(::pactum::PathStyle::Angle),
                    other => ::core::result::Result::Err(::napi::Error::from_reason(
                        ::std::format!("unknown path style `{other}`"),
                    )),
                }
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn route_of_napi(
                env: &::napi::Env,
                endpoint: ::std::string::String,
            ) -> ::napi::Result<::napi::bindgen_prelude::Unknown<'_>> {
                let ep = parse_napi_endpoint(&endpoint)?;
                let value = ::pactum::__serde_json::to_value(ep.route())
                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                crate::json_to_napi(env, &value)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn route_with_napi(
                env: &::napi::Env,
                endpoint: ::std::string::String,
                style: ::std::string::String,
            ) -> ::napi::Result<::napi::bindgen_prelude::Unknown<'_>> {
                let ep = parse_napi_endpoint(&endpoint)?;
                let st = parse_napi_path_style(&style)?;
                let meta = ep.route();
                let rendered = ::pactum::render_segments(meta.segments, st);
                let pattern = ::std::format!("{} {}", meta.method, rendered);
                let obj = ::pactum::__serde_json::json!({
                    "name": meta.name,
                    "method": meta.method,
                    "path": rendered,
                    "pattern": pattern,
                    "status": meta.status,
                    "colon_path": meta.colon_path,
                    "segments": meta.segments,
                });
                crate::json_to_napi(env, &obj)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn format_path_napi(
                endpoint: ::std::string::String,
                args: ::std::vec::Vec<::std::string::String>,
            ) -> ::napi::Result<::std::string::String> {
                let ep = parse_napi_endpoint(&endpoint)?;
                ep.format_path(&args).map_err(crate::pactum_err_to_napi)
            }
        }
    };

    let json_contract_fns = if cfg!(feature = "json") {
        quote! {
            pub fn contract_idl_json() -> ::core::result::Result<::std::string::String, ::pactum::Error> {
                ::pactum::render_idl_json(&contract_catalog())
            }

            pub fn contract_json_schema() -> ::core::result::Result<::std::string::String, ::pactum::Error> {
                ::pactum::render_json_schema(&contract_catalog())
            }

            pub fn contract_openapi_json() -> ::core::result::Result<::std::string::String, ::pactum::Error> {
                ::pactum::render_openapi_json(&contract_catalog(), ::core::option::Option::None)
            }

            pub fn contract_agent_tools_json() -> ::core::result::Result<::std::string::String, ::pactum::Error> {
                ::pactum::render_agent_tools_json(&contract_catalog())
            }

            pub fn contract_typescript() -> ::core::result::Result<::std::string::String, ::pactum::Error> {
                ::pactum::render_typescript(&contract_catalog())
            }

            pub fn contract_typescript_client() -> ::core::result::Result<::std::string::String, ::pactum::Error> {
                ::pactum::render_typescript_client(&contract_catalog())
            }
        }
    } else {
        quote! {}
    };

    let json_contract_host_exports = if cfg!(feature = "json") {
        quote! {
            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn contract_idl_json_host() -> ::core::result::Result<::std::string::String, crate::PactumBindError> {
                ::core::result::Result::Ok(contract_idl_json()?)
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn contract_json_schema_host() -> ::core::result::Result<::std::string::String, crate::PactumBindError> {
                ::core::result::Result::Ok(contract_json_schema()?)
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn contract_openapi_json_host() -> ::core::result::Result<::std::string::String, crate::PactumBindError> {
                ::core::result::Result::Ok(contract_openapi_json()?)
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn contract_agent_tools_json_host() -> ::core::result::Result<::std::string::String, crate::PactumBindError> {
                ::core::result::Result::Ok(contract_agent_tools_json()?)
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn contract_typescript_host() -> ::core::result::Result<::std::string::String, crate::PactumBindError> {
                ::core::result::Result::Ok(contract_typescript()?)
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn contract_typescript_client_host() -> ::core::result::Result<::std::string::String, crate::PactumBindError> {
                ::core::result::Result::Ok(contract_typescript_client()?)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn contract_operations_napi(
                env: &::napi::Env,
            ) -> ::napi::Result<::napi::bindgen_prelude::Unknown<'_>> {
                let value = ::pactum::__serde_json::to_value(contract_operations())
                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                crate::json_to_napi(env, &value)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn contract_idl_json_napi() -> ::napi::Result<::std::string::String> {
                contract_idl_json().map_err(crate::pactum_err_to_napi)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn contract_json_schema_napi() -> ::napi::Result<::std::string::String> {
                contract_json_schema().map_err(crate::pactum_err_to_napi)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn contract_openapi_json_napi() -> ::napi::Result<::std::string::String> {
                contract_openapi_json().map_err(crate::pactum_err_to_napi)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn contract_agent_tools_json_napi() -> ::napi::Result<::std::string::String> {
                contract_agent_tools_json().map_err(crate::pactum_err_to_napi)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn contract_typescript_napi() -> ::napi::Result<::std::string::String> {
                contract_typescript().map_err(crate::pactum_err_to_napi)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn contract_typescript_client_napi() -> ::napi::Result<::std::string::String> {
                contract_typescript_client().map_err(crate::pactum_err_to_napi)
            }
        }
    } else {
        quote! {}
    };

    Ok(quote! {
        #endpoint_tokens

        #ops_mod_tokens

        #[must_use]
        pub fn contract_operations() -> ::std::vec::Vec<::pactum::OperationSpec> {
            let mut __ops = ::std::vec::Vec::new();
            #(#op_push_stmts)*
            __ops
        }

        #[must_use]
        pub fn contract_catalog() -> ::pactum::ContractCatalog {
            #[allow(unused_imports)]
            use ::pactum::DescribeModel as _;
            let mut __commands: ::std::vec::Vec<::pactum::CommandSpec> = ::std::vec::Vec::new();
            #(#command_extends)*
            let mut __events: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::new();
            #(#event_extends)*
            let mut __models: ::std::vec::Vec<::pactum::ModelSchema> = ::std::vec![#(#model_schemas),*];
            #(#cfg_model_pushes)*
            ::pactum::ContractCatalog::new(#name, #version)
                .with_commands(__commands)
                .with_operations(contract_operations())
                .with_events(__events)
                .with_models(__models)
        }

        #json_contract_fns

        #[allow(unexpected_cfgs)]
        mod __pactum_contract_exports {
            use super::*;

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn contract_operations_host() -> ::std::vec::Vec<crate::PactumOperationSpec> {
                contract_operations()
                    .into_iter()
                    .map(crate::PactumOperationSpec::from)
                    .collect()
            }

            #endpoint_host_tokens

            #json_contract_host_exports

            #endpoint_napi_tokens
        }
        #[allow(unused_imports)]
        pub use __pactum_contract_exports::*;
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use quote::quote;

    fn expand_err(tokens: proc_macro2::TokenStream) -> String {
        expand(tokens)
            .expect_err("expected contract expansion to fail")
            .to_string()
    }

    fn path_err(raw: &str) -> String {
        let lit = syn::LitStr::new(raw, proc_macro2::Span::call_site());
        match parse_compile_time_path(&lit) {
            Ok(_) => panic!("expected invalid route path `{raw}` to fail"),
            Err(err) => err.to_string(),
        }
    }

    #[test]
    fn missing_name_is_rejected() {
        let err = expand_err(quote! {
            version: "1.0.0",
            commands: [],
        });
        assert!(err.contains("contract! requires `name: \"...\"`"), "got: {err}");
    }

    #[test]
    fn unknown_contract_field_is_rejected() {
        let err = expand_err(quote! {
            name: "demo",
            bogus_field: 123,
        });
        assert!(
            err.contains("unknown contract! field `bogus_field`"),
            "got: {err}"
        );
    }

    #[test]
    fn route_path_validation_diagnostics() {
        let missing_slash = path_err("todos");
        assert!(
            missing_slash.contains("route path `todos` must start with `/`"),
            "got: {missing_slash}"
        );

        let empty_seg = path_err("/todos//item");
        assert!(
            empty_seg.contains("route path `/todos//item` contains an empty segment"),
            "got: {empty_seg}"
        );

        let wildcard_not_last = path_err("/files/{*rest}/meta");
        assert!(
            wildcard_not_last.contains("must be the final segment"),
            "got: {wildcard_not_last}"
        );

        let unnamed_wildcard = path_err("/files/*");
        assert!(
            unnamed_wildcard.contains("must be named"),
            "got: {unnamed_wildcard}"
        );

        let invalid_param = path_err("/users/{user-id}");
        assert!(
            invalid_param.contains("invalid path parameter `user-id`"),
            "got: {invalid_param}"
        );

        let duplicate_param = path_err("/users/{id}/posts/{id}");
        assert!(
            duplicate_param.contains("duplicate path parameter `id`"),
            "got: {duplicate_param}"
        );

        let space_err = path_err("/items/a b");
        assert!(space_err.contains("whitespace"), "got: {space_err}");

        let frag_err = path_err("/items#frag");
        assert!(frag_err.contains("must not contain `#`"), "got: {frag_err}");

        let dot_err = path_err("/items/../admin");
        assert!(dot_err.contains("dot traversal"), "got: {dot_err}");
    }

    #[test]
    fn rich_operation_clauses_expand_and_validate() {
        let out = expand(quote! {
            name: "shop",
            operations: [
                get_item() -> ItemView @ GET "/items/{id}" = 200
                    params ItemParams
                    query ItemQuery
                    headers AuthHeaders
                    errors [404, 409],
                list_items() -> ItemView @ GET "/items" = 200
                    path_params EmptyParams
                    errors [],
                delete_item() -> () @ DELETE "/items/{id}" = 204,
                health() -> ItemView @ GET "/health" = 200,
            ],
        })
        .expect("valid rich operation should expand")
        .to_string();
        assert!(out.contains("with_path_params"), "missing with_path_params");
        assert!(out.contains("with_query"), "missing with_query");
        assert!(out.contains("with_headers"), "missing with_headers");
        assert!(out.contains("with_errors"), "missing with_errors");
        assert!(out.contains("ItemParams"), "missing ItemParams model registration");
        assert!(out.contains("ItemQuery"), "missing ItemQuery model registration");
        assert!(out.contains("AuthHeaders"), "missing AuthHeaders model registration");
        assert!(out.contains("EmptyParams"), "missing EmptyParams model registration");
        assert!(out.contains("pub mod ops"), "missing ops module");
        assert!(
            out.contains("impl :: pactum :: Operation for ops :: GetItem"),
            "missing Operation impl"
        );
        assert!(
            !out.contains("pub mod ops { use super :: *"),
            "ops module must not glob-import super"
        );
        assert!(out.contains("type Response = ()"), "missing unit response type");
        assert!(!out.contains("\"health\" | \"Health\" | \"health\""), "duplicate napi arm: {out}");

        let custom_ops = expand(quote! {
            name: "shop",
            ops_mod: endpoints,
            operations: [
                health() -> ItemView @ GET "/health" = 200,
            ],
        })
        .expect("custom ops_mod should expand")
        .to_string();
        assert!(custom_ops.contains("pub mod endpoints"), "got: {custom_ops}");
        assert!(
            custom_ops.contains("impl :: pactum :: Operation for endpoints :: Health"),
            "got: {custom_ops}"
        );

        let pascal_clash = expand_err(quote! {
            name: "shop",
            operations: [
                get_item() -> ItemView @ GET "/a" = 200,
                getItem() -> ItemView @ GET "/b" = 200,
            ],
        });
        assert!(
            pascal_clash.contains("collides with another operation's PascalCase type name"),
            "got: {pascal_clash}"
        );

        let reserved_self = expand_err(quote! {
            name: "shop",
            operations: [
                self_() -> ItemView @ GET "/self" = 200,
            ],
        });
        assert!(
            reserved_self.contains("reserved Rust identifier `Self`"),
            "got: {reserved_self}"
        );

        let bad_err_code = expand_err(quote! {
            name: "shop",
            operations: [
                get_item() -> ItemView @ GET "/items" = 200 errors [200],
            ],
        });
        assert!(
            bad_err_code.contains("must be in 400..=599"),
            "got: {bad_err_code}"
        );

        let bad_status = expand_err(quote! {
            name: "shop",
            operations: [
                get_item() -> ItemView @ GET "/items" = 999,
            ],
        });
        assert!(bad_status.contains("100..=599"), "got: {bad_status}");

        let bad_method = expand_err(quote! {
            name: "shop",
            operations: [
                get_item() -> ItemView @ FOOBAR "/items" = 200,
            ],
        });
        assert!(bad_method.contains("unsupported HTTP method"), "got: {bad_method}");

        let unknown_clause = expand_err(quote! {
            name: "shop",
            operations: [
                get_item() -> ItemView @ GET "/items" = 200 bogus Foo,
            ],
        });
        assert!(
            unknown_clause.contains("unknown operation clause `bogus`"),
            "got: {unknown_clause}"
        );

        let dup_query = expand_err(quote! {
            name: "shop",
            operations: [
                get_item() -> ItemView @ GET "/items" = 200 query Q1 query Q2,
            ],
        });
        assert!(
            dup_query.contains("duplicate `query` clause"),
            "got: {dup_query}"
        );
    }
}
