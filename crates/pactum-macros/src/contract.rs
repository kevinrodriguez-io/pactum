use std::collections::HashSet;

use heck::{ToLowerCamelCase, ToSnakeCase, ToUpperCamelCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{bracketed, parenthesized, Expr, Ident, LitInt, LitStr, Path, Result, Token};

struct ContractInput {
    name: LitStr,
    version: Option<Expr>,
    commands: Vec<Path>,
    events: Vec<Path>,
    operations: Vec<OpDef>,
    models: Vec<Path>,
}

struct OpDef {
    name: Ident,
    body: Option<Path>,
    response: Path,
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
    fn parse(input: ParseStream) -> Result<Self> {
        let mut name: Option<LitStr> = None;
        let mut version: Option<Expr> = None;
        let mut commands = Vec::new();
        let mut events = Vec::new();
        let mut operations = Vec::new();
        let mut models = Vec::new();

        while !input.is_empty() {
            let key: Ident = input.parse()?;
            input.parse::<Token![:]>()?;
            match key.to_string().as_str() {
                "name" => {
                    name = Some(input.parse()?);
                }
                "version" => {
                    version = Some(input.parse()?);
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

        let name =
            name.ok_or_else(|| syn::Error::new(input.span(), "contract! requires `name: \"...\"`"))?;
        Ok(Self {
            name,
            version,
            commands,
            events,
            operations,
            models,
        })
    }
}

impl Parse for OpDef {
    fn parse(input: ParseStream) -> Result<Self> {
        let attrs = input.call(syn::Attribute::parse_outer)?;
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
        let response: Path = input.parse()?;
        let (method, path, status) = if input.peek(Token![@]) {
            input.parse::<Token![@]>()?;
            let method: Ident = input.parse()?;
            let path: LitStr = input.parse()?;
            let status = if input.peek(Token![=]) {
                input.parse::<Token![=]>()?;
                let lit: LitInt = input.parse()?;
                Some(lit.base10_parse::<u16>()?)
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
            match kw.to_string().as_str() {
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
            if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                return Err(syn::Error::new(
                    lit.span(),
                    format!("invalid path parameter `{name}` in `{raw}` (use [A-Za-z0-9_]+)"),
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
    if part.contains('{') || part.contains('}') {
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
    if part.contains(['*', ':', '?']) {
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
            CompileSeg::Param(n) => match mode {
                "colon_star" => {
                    out.push(':');
                    out.push_str(n);
                }
                _ => {
                    out.push('{');
                    out.push_str(n);
                    out.push('}');
                }
            },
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

pub fn expand(input: TokenStream) -> Result<TokenStream> {
    let spec: ContractInput = syn::parse2(input)?;
    let name = &spec.name;
    let version = spec
        .version
        .unwrap_or_else(|| syn::parse_quote!(env!("CARGO_PKG_VERSION")));

    let mut seen_models = HashSet::new();
    let mut all_model_paths: Vec<Path> = Vec::new();
    let mut push_model = |p: Path| {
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
        push_model(op.response.clone());
    }
    for p in &spec.models {
        push_model(p.clone());
    }

    let command_extends: Vec<_> = spec
        .commands
        .iter()
        .map(|p| {
            let short = p
                .segments
                .last()
                .map(|s| s.ident.to_string())
                .unwrap_or_default()
                .to_snake_case();
            let cat_fn = format_ident!("{short}_catalog");
            let mut full = p.clone();
            if let Some(last) = full.segments.last_mut() {
                last.ident = cat_fn;
            }
            quote! { __commands.extend(#full()); }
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

    let op_specs: Vec<_> = spec
        .operations
        .iter()
        .map(|op| -> Result<TokenStream> {
            let op_name = op.name.to_string();
            let body_expr = match &op.body {
                Some(b) => {
                    let short = b
                        .segments
                        .last()
                        .map(|s| s.ident.to_string())
                        .unwrap_or_default();
                    quote! { ::core::option::Option::Some(#short.to_string()) }
                }
                None => quote! { ::core::option::Option::None },
            };
            let resp_short = op
                .response
                .segments
                .last()
                .map(|s| s.ident.to_string())
                .unwrap_or_default();
            let route_chain = match (&op.method, &op.path, op.status) {
                (Some(m), Some(p), st) => {
                    let segs = parse_compile_time_path(p)?;
                    let canon_path = render_compile_segs(&segs, "brace_star");
                    let m_str = m.to_string().to_ascii_uppercase();
                    let st_expr = match st {
                        Some(code) => quote! { ::core::option::Option::Some(#code) },
                        None => quote! { ::core::option::Option::None },
                    };
                    quote! { .with_route(#m_str, #canon_path, #st_expr) }
                }
                _ => quote! {},
            };
            let short_name = |p: &Path| {
                p.segments
                    .last()
                    .map(|s| s.ident.to_string())
                    .unwrap_or_default()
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
                quote! { .with_errors(vec![#(#codes),*]) }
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
                ::pactum::OperationSpec::new(#op_name, #body_expr, #resp_short)
                    #route_chain
                    #params_chain
                    #query_chain
                    #headers_chain
                    #errors_chain
                    #doc_chain
                    #deprecated_chain
            })
        })
        .collect::<Result<Vec<_>>>()?;

    let model_schemas: Vec<_> = all_model_paths
        .iter()
        .map(|p| {
            quote! { <#p as ::pactum::DescribeModel>::model_schema() }
        })
        .collect();

    let mut variant_idents = Vec::new();
    let mut route_arms = Vec::new();
    let mut napi_match_arms = Vec::new();

    for op in &spec.operations {
        if let (Some(m), Some(p)) = (&op.method, &op.path) {
            let segs = parse_compile_time_path(p)?;
            let canon_brace_star = render_compile_segs(&segs, "brace_star");
            let go_path = render_compile_segs(&segs, "brace_dots");
            let colon_path = render_compile_segs(&segs, "colon_star");
            let op_name = op.name.to_string();
            let op_pascal = op_name.to_upper_camel_case();
            let op_camel = op_name.to_lower_camel_case();
            let variant_ident = format_ident!("{op_pascal}");
            let m_str = m.to_string().to_ascii_uppercase();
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

            variant_idents.push(variant_ident.clone());
            route_arms.push(quote! {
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
            napi_match_arms.push(quote! {
                #op_name | #op_pascal | #op_camel => super::Endpoint::#variant_ident
            });
        }
    }

    let endpoint_tokens = if variant_idents.is_empty() {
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
                #(#variant_idents),*
            }

            impl Endpoint {
                pub const ALL: &'static [Self] = &[#(Self::#variant_idents),*];

                pub const fn route(self) -> ::pactum::RouteMeta {
                    match self {
                        #(#route_arms),*
                    }
                }

                pub const fn name(self) -> &'static str {
                    self.route().name
                }

                pub const fn method(self) -> &'static str {
                    self.route().method
                }

                pub const fn path(self) -> &'static str {
                    self.route().path
                }

                pub const fn pattern(self) -> &'static str {
                    self.route().pattern
                }

                pub const fn status(self) -> u16 {
                    self.route().status
                }

                pub const fn colon_path(self) -> &'static str {
                    self.route().colon_path
                }

                pub const fn segments(self) -> &'static [::pactum::PathSegmentMeta] {
                    self.route().segments
                }

                pub fn path_with(self, style: ::pactum::PathStyle) -> ::std::string::String {
                    ::pactum::render_segments(self.segments(), style)
                }

                pub fn pattern_with(self, style: ::pactum::PathStyle) -> ::std::string::String {
                    format!("{} {}", self.method(), self.path_with(style))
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

    let endpoint_host_tokens = if variant_idents.is_empty() {
        quote! {}
    } else {
        quote! {
            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn route_of(endpoint: Endpoint) -> PactumRoute {
                PactumRoute::from(endpoint.route())
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn route_with(endpoint: Endpoint, style: PactumPathStyle) -> PactumRoute {
                PactumRoute::from_meta_styled(
                    endpoint.route(),
                    ::core::option::Option::Some(style.into()),
                )
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn format_path(
                endpoint: Endpoint,
                args: ::std::vec::Vec<::std::string::String>,
            ) -> ::core::result::Result<::std::string::String, PactumBindError> {
                Ok(endpoint.format_path(&args)?)
            }
        }
    };

    let endpoint_napi_tokens = if variant_idents.is_empty() || !cfg!(feature = "json") {
        quote! {}
    } else {
        quote! {
            #[cfg(feature = "napi")]
            fn parse_napi_endpoint(endpoint: &str) -> ::napi::Result<super::Endpoint> {
                match endpoint {
                    #(#napi_match_arms,)*
                    other => ::core::result::Result::Err(::napi::Error::from_reason(
                        format!("unknown endpoint `{other}`"),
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
                        format!("unknown path style `{other}`"),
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
                json_to_napi(env, &value)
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
                let pattern = format!("{} {}", meta.method, rendered);
                let obj = ::pactum::__serde_json::json!({
                    "name": meta.name,
                    "method": meta.method,
                    "path": rendered,
                    "pattern": pattern,
                    "status": meta.status,
                    "colon_path": meta.colon_path,
                    "segments": meta.segments,
                });
                json_to_napi(env, &obj)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn format_path_napi(
                endpoint: ::std::string::String,
                args: ::std::vec::Vec<::std::string::String>,
            ) -> ::napi::Result<::std::string::String> {
                let ep = parse_napi_endpoint(&endpoint)?;
                ep.format_path(&args).map_err(pactum_err_to_napi)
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
            pub fn contract_idl_json_host() -> ::core::result::Result<::std::string::String, PactumBindError> {
                Ok(contract_idl_json()?)
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn contract_json_schema_host() -> ::core::result::Result<::std::string::String, PactumBindError> {
                Ok(contract_json_schema()?)
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn contract_openapi_json_host() -> ::core::result::Result<::std::string::String, PactumBindError> {
                Ok(contract_openapi_json()?)
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn contract_agent_tools_json_host() -> ::core::result::Result<::std::string::String, PactumBindError> {
                Ok(contract_agent_tools_json()?)
            }

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn contract_typescript_host() -> ::core::result::Result<::std::string::String, PactumBindError> {
                Ok(contract_typescript()?)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn contract_operations_napi(
                env: &::napi::Env,
            ) -> ::napi::Result<::napi::bindgen_prelude::Unknown<'_>> {
                let value = ::pactum::__serde_json::to_value(contract_operations())
                    .map_err(|err| ::napi::Error::from_reason(err.to_string()))?;
                json_to_napi(env, &value)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn contract_idl_json_napi() -> ::napi::Result<::std::string::String> {
                contract_idl_json().map_err(pactum_err_to_napi)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn contract_json_schema_napi() -> ::napi::Result<::std::string::String> {
                contract_json_schema().map_err(pactum_err_to_napi)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn contract_openapi_json_napi() -> ::napi::Result<::std::string::String> {
                contract_openapi_json().map_err(pactum_err_to_napi)
            }

            #[cfg(feature = "napi")]
            #[::napi_derive::napi]
            pub fn contract_typescript_napi() -> ::napi::Result<::std::string::String> {
                contract_typescript().map_err(pactum_err_to_napi)
            }
        }
    } else {
        quote! {}
    };

    Ok(quote! {
        #endpoint_tokens

        pub fn contract_operations() -> ::std::vec::Vec<::pactum::OperationSpec> {
            vec![#(#op_specs),*]
        }

        pub fn contract_catalog() -> ::pactum::ContractCatalog {
            #[allow(unused_imports)]
            use ::pactum::DescribeModel as _;
            let mut __commands: ::std::vec::Vec<::pactum::CommandSpec> = ::std::vec::Vec::new();
            #(#command_extends)*
            let mut __events: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::new();
            #(#event_extends)*
            ::pactum::ContractCatalog::new(#name, #version)
                .with_commands(__commands)
                .with_operations(contract_operations())
                .with_events(__events)
                .with_models(vec![#(#model_schemas),*])
        }

        #json_contract_fns

        #[allow(unexpected_cfgs)]
        mod __pactum_contract_exports {
            use super::*;

            #[cfg(feature = "uniffi")]
            #[::uniffi::export]
            pub fn contract_operations_host() -> ::std::vec::Vec<PactumOperationSpec> {
                contract_operations().into_iter().map(PactumOperationSpec::from).collect()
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
