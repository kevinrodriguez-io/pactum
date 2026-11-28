//! Zero-WASM OpenAPI contact directory contract. No IO, no UniFFI, no WASM.
#![allow(unexpected_cfgs)]

use serde::{Deserialize, Serialize};
use wire::{contract, define_rule, export, WireModel};

define_rule! {
    pub rule contact_handle: String => [
        norm(trim, lowercase),
        check(string(min = 2, max = 32), charset("a-z0-9_-")),
    ];

    pub rule tag: String => [
        norm(trim, lowercase),
        check(slug, string(min = 1, max = 24)),
    ];
}

pub fn not_placeholder_name(name: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    !matches!(lower.as_str(), "test" | "unknown" | "n/a" | "placeholder")
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(rename_all = "camelCase")]
pub struct CreateContactBody {
    #[check(rule = contact_handle)]
    pub handle: String,
    #[norm(trim)]
    #[check(
        string(min = 1, max = 80),
        with(not_placeholder_name, code = "PLACEHOLDER_NAME", reason = "real name required")
    )]
    pub full_name: String,
    #[norm(trim)]
    #[check(any(email, phone))]
    pub reach_at: String,
    #[check(list(max = 5, unique), each(rule = tag))]
    pub tags: Vec<String>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(rename_all = "camelCase")]
pub struct ContactView {
    pub id: i64,
    pub handle: String,
    pub full_name: String,
    pub reach_at: String,
    pub tags: Vec<String>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct ContactListView {
    #[check(nested)]
    pub contacts: Vec<ContactView>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct OkView {
    pub ok: bool,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct ErrorView {
    pub code: String,
    pub reason: String,
    #[serde(default)]
    pub violations: Vec<wire::FieldViolation>,
}

contract! {
    name: "contacts",
    operations: [
        list_contacts() -> ContactListView @ GET "/api/contacts" = 200,
        create_contact(CreateContactBody) -> ContactView @ POST "/api/contacts" = 201,
        delete_contact() -> OkView @ DELETE "/api/contacts/{id}" = 200,
    ],
    models: [
        CreateContactBody,
        ContactView,
        ContactListView,
        OkView,
        ErrorView,
    ],
}
