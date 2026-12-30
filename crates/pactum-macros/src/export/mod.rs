use pactum_syntax::scope::parse_scope_config;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::parse::Parser;
use syn::spanned::Spanned;
use syn::{Error, Ident, Item, Meta, Path, Result, TypeParamBound};

mod function;
mod model;
mod trait_bridge;

pub(crate) const DEFAULT_MAX_FRAME_BYTES: usize = 512_000;

#[derive(Clone)]
pub(crate) struct ExportScopeOpt {
    pub name: Ident,
    pub resolver: Option<Path>,
    pub feature: Option<String>,
    pub scope_type: Option<Path>,
}

pub(crate) struct ExportOpts {
    pub max_frame_bytes: usize,
    pub has_custom_max_frame_bytes: bool,
    pub reply_enum: Option<Ident>,
    pub resolver: Option<Path>,
    pub feature: Option<String>,
    pub scopes: Vec<ExportScopeOpt>,
}

fn single_trait_path(bounds: &[TypeParamBound]) -> Result<Path> {
    if bounds.len() == 1 {
        if let TypeParamBound::Trait(tb) = &bounds[0] {
            if tb.lifetimes.is_none() && tb.modifiers == syn::TraitBoundModifiers::default() {
                return Ok(tb.path.clone());
            }
        }
    }
    Err(Error::new(
        bounds
            .first()
            .map_or_else(proc_macro2::Span::call_site, Spanned::span),
        "#[export] scope resolver must be a single trait path",
    ))
}

fn parse_opts(attr: TokenStream) -> Result<ExportOpts> {
    let mut opts = ExportOpts {
        max_frame_bytes: DEFAULT_MAX_FRAME_BYTES,
        has_custom_max_frame_bytes: false,
        reply_enum: None,
        resolver: None,
        feature: None,
        scopes: Vec::new(),
    };
    if attr.is_empty() {
        return Ok(opts);
    }
    let parser = |input: syn::parse::ParseStream<'_>| {
        while !input.is_empty() {
            let key: Ident = input.parse()?;
            if key == "scope" {
                let content;
                syn::parenthesized!(content in input);
                let parsed = parse_scope_config(&content)?;
                let resolver = parsed
                    .resolver
                    .as_deref()
                    .map(single_trait_path)
                    .transpose()?;
                opts.scopes.push(ExportScopeOpt {
                    name: parsed.name,
                    resolver,
                    feature: parsed.feature,
                    scope_type: parsed.scope_type,
                });
            } else {
                input.parse::<syn::Token![=]>()?;
                match key.to_string().as_str() {
                    "max_frame_bytes" => {
                        let lit: syn::LitInt = input.parse()?;
                        opts.max_frame_bytes = lit.base10_parse()?;
                        opts.has_custom_max_frame_bytes = true;
                    }
                    "reply_enum" => {
                        let ident: Ident = input.parse()?;
                        opts.reply_enum = Some(ident);
                    }
                    "resolver" => {
                        opts.resolver = Some(input.parse::<Path>()?);
                    }
                    "feature" => {
                        let s: syn::LitStr = input.parse()?;
                        opts.feature = Some(s.value());
                    }
                    other => {
                        return Err(Error::new(
                            key.span(),
                            format!("unknown #[export] argument `{other}`"),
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
    };
    parser.parse2(attr)?;
    Ok(opts)
}

pub fn expand(attr: TokenStream, item: Item) -> Result<TokenStream> {
    match item {
        Item::Struct(item) => {
            let opts = parse_opts(attr)?;
            model::expand_struct(item, &opts)
        }
        Item::Enum(item) => {
            let opts = parse_opts(attr)?;
            model::expand_enum(item, &opts)
        }
        Item::Fn(item) => {
            let opts = parse_opts(attr)?;
            function::expand_fn(&opts, &item)
        }
        Item::Trait(item) => {
            let opts = parse_opts(attr)?;
            trait_bridge::expand_trait(&opts, item)
        }
        other => Err(Error::new_spanned(
            other,
            "#[pactum::export] only supports structs, enums, traits, and functions",
        )),
    }
}

pub(crate) fn cfg_for_feature(feature: Option<&str>) -> TokenStream {
    match feature {
        Some(f) => quote! { #[cfg(feature = #f)] },
        None => TokenStream::new(),
    }
}

pub(crate) fn companion_path(path: &Path, suffix: &str) -> Path {
    let mut out = path.clone();
    if let Some(last) = out.segments.last_mut() {
        last.ident = format_ident!("{}_{}", last.ident, suffix);
    }
    out
}

pub(crate) fn parse_reply(attrs: &[syn::Attribute]) -> Result<Option<Path>> {
    for attr in attrs {
        let segs = &attr.path().segments;
        let is_reply = match segs.len() {
            1 => segs[0].ident == "reply",
            2 => segs[0].ident == "pactum" && segs[1].ident == "reply",
            _ => false,
        };
        if !is_reply {
            continue;
        }
        match &attr.meta {
            Meta::List(list) => {
                let path: Path = syn::parse2(list.tokens.clone())?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use quote::quote;

    fn expand_err(attr: TokenStream, item: TokenStream) -> String {
        let parsed_item: Item = syn::parse2(item).expect("valid Item");
        expand(attr, parsed_item)
            .expect_err("expected #[pactum::export] to fail")
            .to_string()
    }

    #[test]
    fn rejects_unsupported_item_kind() {
        let err = expand_err(quote! {}, quote! { type Alias = i32; });
        assert!(
            err.contains("#[pactum::export] only supports structs, enums, traits, and functions"),
            "got: {err}"
        );
    }

    #[test]
    fn rejects_unknown_export_argument() {
        let err = expand_err(
            quote! { unknown_arg = 1 },
            quote! { fn helper(x: i32) -> i32 { x } },
        );
        assert!(
            err.contains("unknown #[export] argument `unknown_arg`"),
            "got: {err}"
        );
    }

    #[test]
    fn rejects_unknown_scope_argument() {
        let err = expand_err(
            quote! { scope(server, bogus = Foo) },
            quote! { struct Item { name: String } },
        );
        assert!(
            err.contains("unknown scope(...) argument `bogus`"),
            "got: {err}"
        );
    }

    #[test]
    fn rejects_multi_bound_scope_resolver() {
        let err = expand_err(
            quote! { scope(server, resolver = Foo + Bar) },
            quote! { struct Item { name: String } },
        );
        assert!(
            err.contains("#[export] scope resolver must be a single trait path"),
            "got: {err}"
        );
    }

    fn expand_ok(attr: TokenStream, item: TokenStream) -> String {
        let parsed_item: Item = syn::parse2(item).expect("valid Item");
        expand(attr, parsed_item)
            .expect("expected #[pactum::export] to succeed")
            .to_string()
    }

    #[test]
    fn newtype_struct_uses_boltffi_custom_type_instead_of_data() {
        let out = expand_ok(quote! {}, quote! { pub struct HostId(pub String); });
        assert!(out.contains("custom_type"), "got: {out}");
        assert!(!out.contains("boltffi :: data"), "got: {out}");
    }

    #[test]
    fn named_struct_uses_boltffi_data() {
        let out = expand_ok(quote! {}, quote! { pub struct Named { pub name: String } });
        assert!(out.contains("boltffi :: data"), "got: {out}");
        assert!(!out.contains("custom_type"), "got: {out}");
    }

    #[test]
    fn fn_with_same_name_arg_is_hygienic() {
        let out = expand_ok(
            quote! {},
            quote! { pub fn slug(slug: &str, env: &str) -> String { format!("{slug}-{env}") } },
        );
        assert!(out.contains("super :: slug"), "got: {out}");
        assert!(out.contains("boltffi :: export"), "got: {out}");
    }

    #[test]
    fn sync_fn_preserves_borrowed_str_and_primitive_slices_while_async_lowers_to_owned() {
        let sync_out = expand_ok(
            quote! {},
            quote! {
                pub fn inspect(text: &str, bytes: &[u8], scores: &[i32], items: &[Item]) -> usize {
                    text.len() + bytes.len() + scores.len() + items.len()
                }
            },
        );
        let sync_file: syn::File = syn::parse_str(&sync_out).expect("valid rust");
        let sync_wrapper = sync_file
            .items
            .iter()
            .find_map(|it| match it {
                syn::Item::Mod(m) => m.content.as_ref().and_then(|(_, items)| {
                    items.iter().find_map(|inner| match inner {
                        syn::Item::Fn(f) => Some(quote!(#f).to_string()),
                        _ => None,
                    })
                }),
                _ => None,
            })
            .expect("boltffi wrapper fn");
        assert!(sync_wrapper.contains("text : & str"), "got: {sync_wrapper}");
        assert!(sync_wrapper.contains("bytes : & [u8]"), "got: {sync_wrapper}");
        assert!(sync_wrapper.contains("scores : & [i32]"), "got: {sync_wrapper}");
        assert!(
            sync_wrapper.contains("items : :: std :: vec :: Vec < Item >"),
            "got: {sync_wrapper}"
        );

        let async_out = expand_ok(
            quote! {},
            quote! {
                pub async fn inspect_async(text: &str, bytes: &[u8], scores: &[i32]) -> usize {
                    text.len() + bytes.len() + scores.len()
                }
            },
        );
        let async_file: syn::File = syn::parse_str(&async_out).expect("valid rust");
        let async_wrapper = async_file
            .items
            .iter()
            .find_map(|it| match it {
                syn::Item::Mod(m) => m.content.as_ref().and_then(|(_, items)| {
                    items.iter().find_map(|inner| match inner {
                        syn::Item::Fn(f) => Some(quote!(#f).to_string()),
                        _ => None,
                    })
                }),
                _ => None,
            })
            .expect("boltffi async wrapper fn");
        assert!(
            async_wrapper.contains("text : :: std :: string :: String"),
            "got: {async_wrapper}"
        );
        assert!(
            async_wrapper.contains("bytes : :: std :: vec :: Vec < u8 >"),
            "got: {async_wrapper}"
        );
        assert!(
            async_wrapper.contains("scores : :: std :: vec :: Vec < i32 >"),
            "got: {async_wrapper}"
        );
    }

    #[test]
    fn export_enum_fallback_preserves_serde_rename_optional_and_flatten() {
        let out = expand_ok(
            quote! {},
            quote! {
                #[serde(tag = "command", rename_all = "snake_case")]
                pub enum Cmd {
                    #[reply(Ack)]
                    #[serde(rename_all = "camelCase")]
                    SendNote {
                        user_name: Option<String>,
                        #[serde(default)]
                        retry_count: u32,
                        #[serde(flatten)]
                        meta: Meta,
                    },
                }
            },
        );
        assert!(out.contains("\"send_note\""), "got: {out}");
        assert!(out.contains("\"userName\""), "got: {out}");
        assert!(out.contains("\"retryCount\""), "got: {out}");
        assert!(out.contains("optional : true"), "got: {out}");
        assert!(out.contains("flatten : true"), "got: {out}");

        let plain = expand_ok(
            quote! {},
            quote! {
                pub enum PlainCmd {
                    #[reply(Ack)]
                    SendNote(String, Option<u32>),
                }
            },
        );
        assert!(plain.contains("\"SendNote\""), "got: {plain}");
        assert!(!plain.contains("\"sendNote\""), "got: {plain}");
        assert!(plain.contains("\"field_0\""), "got: {plain}");
        assert!(plain.contains("\"field_1\""), "got: {plain}");
        assert!(plain.contains("optional : true"), "got: {plain}");
    }
}
