//! Proc-macros for wire contract exports and command catalogs.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Item};

mod export;

/// Export encode/decode helpers (and a command catalog for enums with `#[reply]`).
///
/// ```ignore
/// #[derive(WireModel, Serialize, Deserialize)]
/// #[wire::export]
/// pub struct NoteView { pub note_id: String }
/// ```
#[proc_macro_attribute]
pub fn export(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let item = parse_macro_input!(item as Item);
    match export::expand(item) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Record IDL metadata only. Generates no functions.
#[proc_macro_attribute]
pub fn describe(attr: TokenStream, item: TokenStream) -> TokenStream {
    let _ = attr;
    let item = parse_macro_input!(item as Item);
    quote! { #item }.into()
}

/// Alias kept for derive-style docs; prefer `#[wire::export]`.
#[proc_macro_derive(WireExport)]
pub fn derive_wire_export(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match export::expand_derive(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}
