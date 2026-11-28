use bookmarks_contract::{
    bookmark_domain, contract_openapi_json, encode_create_bookmark_body, CreateBookmarkBody,
};
use wire::WireFormat;

#[test]
fn url_must_be_https_and_rating_is_bounded() {
    let err = encode_create_bookmark_body(
        CreateBookmarkBody {
            url: "http://example.com".into(),
            title: "Example".into(),
            tags: vec!["rust".into()],
            rating: 5,
        },
        WireFormat::Json,
    )
    .unwrap_err();
    assert_eq!(err.code(), "INVALID_URL");

    let err = encode_create_bookmark_body(
        CreateBookmarkBody {
            url: "https://example.com".into(),
            title: "Example".into(),
            tags: vec!["rust".into()],
            rating: 9,
        },
        WireFormat::Json,
    )
    .unwrap_err();
    assert_eq!(err.code(), "NUMBER_TOO_LARGE");

    let err = encode_create_bookmark_body(
        CreateBookmarkBody {
            url: "https://example.com".into(),
            title: "Example".into(),
            tags: vec![" Rust ".into(), "rust".into()],
            rating: 5,
        },
        WireFormat::Json,
    )
    .unwrap_err();
    assert_eq!(err.code(), "LIST_NOT_UNIQUE");

    let oa = contract_openapi_json().unwrap();
    assert!(oa.contains("/api/bookmarks"));

    assert_eq!(
        bookmark_domain("  https://Docs.Rust-Lang.org:443/book?q=1 ".into()),
        "docs.rust-lang.org"
    );
}
