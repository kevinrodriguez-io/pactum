//! Bookmark contract. Go and the browser consume the generated bindings.

use serde::{Deserialize, Serialize};
use wire::{contract, define_rule, export, WireModel};

#[cfg(feature = "uniffi")]
wire::setup_uniffi!();

/// Extract the lowercase host domain from a URL (direct `#[uniffi::export]` alongside `wire`).
#[cfg_attr(feature = "uniffi", ::uniffi::export)]
pub fn bookmark_domain(url: String) -> String {
    let trimmed = url.trim();
    let without_scheme = trimmed
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(trimmed);
    let authority = without_scheme.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    let host = if let Some(ipv6) = host_port.strip_prefix('[') {
        ipv6.split(']').next().unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    host.trim().to_ascii_lowercase()
}

define_rule! {
    pub rule tag: String => [
        norm(trim, lowercase),
        check(slug, string(min = 1, max = 32)),
    ];
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct CreateBookmarkBody {
    #[norm(trim)]
    #[check(https_url, string(min = 10, max = 2048))]
    pub url: String,
    #[norm(trim)]
    #[check(string(min = 1, max = 140))]
    pub title: String,
    #[check(list(min = 1, max = 8, unique), each(rule = tag))]
    pub tags: Vec<String>,
    #[check(number(min = 1, max = 5))]
    pub rating: u8,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct BookmarkView {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub tags: Vec<String>,
    pub rating: u8,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct BookmarkListView {
    #[check(nested)]
    pub bookmarks: Vec<BookmarkView>,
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
}

contract! {
    name: "bookmarks",
    operations: [
        list_bookmarks() -> BookmarkListView @ GET "/api/bookmarks" = 200,
        create_bookmark(CreateBookmarkBody) -> BookmarkView @ POST "/api/bookmarks" = 201,
    ],
    models: [CreateBookmarkBody, BookmarkView, BookmarkListView, OkView, ErrorView],
}
