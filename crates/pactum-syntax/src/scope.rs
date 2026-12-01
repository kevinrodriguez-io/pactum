use syn::ext::IdentExt;
use syn::parse::ParseStream;
use syn::{Error, Ident, LitStr, Path, Result, Token, TypeParamBound};

/// Parsed `scope(name, resolver = ..., feature = ..., scope_type = ...)` configuration
/// shared across `#[pactum(...)]` and `#[pactum::export(...)]`.
#[derive(Clone)]
pub struct ScopeConfig {
    pub name: Ident,
    pub resolver: Option<Vec<TypeParamBound>>,
    pub feature: Option<String>,
    pub scope_type: Option<Path>,
}

/// Parse one or more `+`-separated trait bounds (`A + B`).
pub fn parse_type_param_bounds(input: ParseStream<'_>) -> Result<Vec<TypeParamBound>> {
    let mut bounds = Vec::new();
    loop {
        bounds.push(input.parse::<TypeParamBound>()?);
        if input.peek(Token![+]) {
            let _ = input.parse::<Token![+]>()?;
        } else {
            break;
        }
    }
    Ok(bounds)
}

/// Parse the contents inside `scope(...)`.
pub fn parse_scope_config(input: ParseStream<'_>) -> Result<ScopeConfig> {
    let name: Ident = input.parse()?;
    let mut cfg = ScopeConfig {
        name,
        resolver: None,
        feature: None,
        scope_type: None,
    };
    while input.peek(Token![,]) {
        let _ = input.parse::<Token![,]>()?;
        if input.is_empty() {
            break;
        }
        let key = Ident::parse_any(input)?;
        input.parse::<Token![=]>()?;
        match key.to_string().as_str() {
            "resolver" => {
                cfg.resolver = Some(parse_type_param_bounds(input)?);
            }
            "feature" => {
                let s: LitStr = input.parse()?;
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
    if !input.is_empty() {
        return Err(input.error("expected `,` between scope(...) arguments"));
    }
    Ok(cfg)
}
