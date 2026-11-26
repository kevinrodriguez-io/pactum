//! Bookmark contract. Go and the browser consume the generated bindings.

use serde::{Deserialize, Serialize};
use wire::{export, WireModel};

#[cfg(feature = "uniffi")]
wire::setup_uniffi!();

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct CreateBookmarkBody {
    #[norm(trim)]
    #[check(starts_with("https://"), string(min = 10, max = 2048))]
    pub url: String,
    #[norm(trim)]
    #[check(string(min = 1, max = 140))]
    pub title: String,
    #[check(list(min = 1, max = 8, unique))]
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
