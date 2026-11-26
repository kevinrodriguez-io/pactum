use heck::{ToLowerCamelCase, ToSnakeCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{DeriveInput, Error, Fields, Item, ItemEnum, ItemStruct, Meta, Result};

pub fn expand(item: Item) -> Result<TokenStream> {
    match item {
        Item::Struct(item) => expand_struct(item),
        Item::Enum(item) => expand_enum(item),
        other => Err(Error::new_spanned(
            other,
            "#[wire::export] only supports structs and enums",
        )),
    }
}

pub fn expand_derive(input: DeriveInput) -> Result<TokenStream> {
    let name = &input.ident;
    let snake = name.to_string().to_snake_case();
    let decode_fn = format_ident!("decode_{snake}");
    let encode_fn = format_ident!("encode_{snake}");
    Ok(quote! {
        pub fn #decode_fn(
            bytes: &[u8],
            format: ::wire::WireFormat,
        ) -> ::core::result::Result<#name, ::wire::WireError> {
            ::wire::decode::<#name>(bytes, format, 512_000)
        }

        pub fn #encode_fn(
            value: #name,
            format: ::wire::WireFormat,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::wire::WireError> {
            ::wire::encode(value, format, 512_000)
        }
    })
}

fn expand_struct(item: ItemStruct) -> Result<TokenStream> {
    let name = &item.ident;
    let snake = name.to_string().to_snake_case();
    let decode_fn = format_ident!("decode_{snake}");
    let encode_fn = format_ident!("encode_{snake}");
    let host = host_fns(name, &decode_fn, &encode_fn);
    Ok(quote! {
        #[cfg_attr(feature = "uniffi", derive(::uniffi::Record))]
        #item

        pub fn #decode_fn(
            bytes: &[u8],
            format: ::wire::WireFormat,
        ) -> ::core::result::Result<#name, ::wire::WireError> {
            ::wire::decode::<#name>(bytes, format, 512_000)
        }

        pub fn #encode_fn(
            value: #name,
            format: ::wire::WireFormat,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::wire::WireError> {
            ::wire::encode(value, format, 512_000)
        }

        #host
    })
}

fn expand_enum(item: ItemEnum) -> Result<TokenStream> {
    let name = &item.ident;
    let snake = name.to_string().to_snake_case();
    let decode_fn = format_ident!("decode_{snake}");
    let encode_fn = format_ident!("encode_{snake}");
    let catalog_fn = format_ident!("{snake}_catalog");

    let mut commands = Vec::new();
    for variant in &item.variants {
        let reply = parse_reply(&variant.attrs)?;
        let Some(reply) = reply else { continue };
        let wire_name = variant.ident.to_string().to_lower_camel_case();
        let fields = match &variant.fields {
            Fields::Named(named) => named
                .named
                .iter()
                .map(|f| {
                    let fname = f.ident.as_ref().unwrap().to_string();
                    let t = &f.ty;
                    let ty = quote!(#t).to_string().replace(' ', "");
                    quote! {
                        ::wire::FieldSchema {
                            name: #fname.to_string(),
                            type_name: #ty.to_string(),
                            optional: false,
                            normalizers: ::std::vec::Vec::new(),
                            invariants: ::std::vec::Vec::new(),
                        }
                    }
                })
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        commands.push(quote! {
            ::wire::CommandSpec {
                name: #wire_name.to_string(),
                reply: #reply.to_string(),
                fields: vec![#(#fields),*],
                invariants: ::std::vec::Vec::new(),
            }
        });
    }

    let host = host_fns(name, &decode_fn, &encode_fn);
    let catalog = if commands.is_empty() {
        quote! {}
    } else {
        quote! {
            pub fn #catalog_fn() -> ::std::vec::Vec<::wire::CommandSpec> {
                // Prefer DescribeModel when available so invariants match the derive.
                #[allow(unused_imports)]
                use ::wire::DescribeModel as _;
                let schema = <#name as ::wire::DescribeModel>::model_schema();
                if !schema.commands.is_empty() {
                    schema.commands
                } else {
                    vec![#(#commands),*]
                }
            }
        }
    };

    Ok(quote! {
        #[cfg_attr(feature = "uniffi", derive(::uniffi::Enum))]
        #item

        pub fn #decode_fn(
            bytes: &[u8],
            format: ::wire::WireFormat,
        ) -> ::core::result::Result<#name, ::wire::WireError> {
            ::wire::decode::<#name>(bytes, format, 512_000)
        }

        pub fn #encode_fn(
            value: #name,
            format: ::wire::WireFormat,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, ::wire::WireError> {
            ::wire::encode(value, format, 512_000)
        }

        #host
        #catalog
    })
}

fn host_fns(name: &syn::Ident, decode_fn: &syn::Ident, encode_fn: &syn::Ident) -> TokenStream {
    let decode_host = format_ident!("{decode_fn}_host");
    let encode_host = format_ident!("{encode_fn}_host");
    quote! {
        #[cfg(feature = "uniffi")]
        #[::uniffi::export]
        pub fn #decode_host(
            bytes: ::std::vec::Vec<u8>,
            format: HostFormat,
        ) -> ::core::result::Result<#name, WireBindError> {
            Ok(#decode_fn(&bytes, format.into())?)
        }

        #[cfg(feature = "uniffi")]
        #[::uniffi::export]
        pub fn #encode_host(
            value: #name,
            format: HostFormat,
        ) -> ::core::result::Result<::std::vec::Vec<u8>, WireBindError> {
            Ok(#encode_fn(value, format.into())?)
        }
    }
}

fn parse_reply(attrs: &[syn::Attribute]) -> Result<Option<String>> {
    for attr in attrs {
        let is_reply = attr
            .path()
            .segments
            .last()
            .is_some_and(|s| s.ident == "reply");
        if !is_reply {
            continue;
        }
        match &attr.meta {
            Meta::List(list) => {
                let path: syn::Path = syn::parse2(list.tokens.clone())?;
                let name = path
                    .segments
                    .last()
                    .map(|s| s.ident.to_string())
                    .unwrap_or_else(|| quote!(#path).to_string().replace(' ', ""));
                return Ok(Some(name));
            }
            Meta::Path(path) => {
                return Ok(Some(
                    path.get_ident()
                        .map(|i| i.to_string())
                        .unwrap_or_else(|| quote!(#path).to_string().replace(' ', "")),
                ));
            }
            _ => {}
        }
    }
    Ok(None)
}
