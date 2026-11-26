use bookmarks_contract::{encode_create_bookmark_body, CreateBookmarkBody};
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
    assert_eq!(err.code(), "STRING_PREFIX");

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
}
