#![cfg(all(feature = "json", feature = "msgpack"))]

use proptest::prelude::*;
use pactum_core::{
    format_segments, parse_path_template, peek_string_field_bounded, render_owned_segments, Error,
    Format, PathSegmentMeta, PathStyle,
};

const ALL_STYLES: [PathStyle; 7] = [
    PathStyle::Brace,
    PathStyle::BraceStar,
    PathStyle::BraceDots,
    PathStyle::BracePath,
    PathStyle::ColonStar,
    PathStyle::ColonWildcard,
    PathStyle::Angle,
];

const SAMPLE_SEGMENTS: &[PathSegmentMeta] = &[
    PathSegmentMeta::Static("api"),
    PathSegmentMeta::Static("orgs"),
    PathSegmentMeta::Param("org_id"),
    PathSegmentMeta::Static("items"),
    PathSegmentMeta::Param("item_id"),
];

proptest! {
    #[test]
    fn path_template_parser_and_renderer_never_panic(raw in "\\PC*") {
        if let Ok(segs) = parse_path_template(&raw) {
            for style in ALL_STYLES {
                let rendered = render_owned_segments(&segs, style);
                prop_assert!(rendered.starts_with('/'));
            }
        }
    }

    #[test]
    fn format_segments_percent_encodes_params_without_panicking(
        org in "[a-zA-Z0-9 _./%?#]{0,32}",
        item in "\\PC{0,32}",
    ) {
        let out = format_segments(SAMPLE_SEGMENTS, &[org.as_str(), item.as_str()]);
        if let Ok(url) = out {
            prop_assert!(url.starts_with("/api/orgs/"));
            prop_assert!(!url.contains(' '));
            // Only the 5 structural slashes from `/api/orgs/{org}/items/{item}` should appear.
            prop_assert_eq!(url.matches('/').count(), 5);
        }
    }

    #[test]
    fn peek_never_panics_and_enforces_frame_limit(
        bytes in proptest::collection::vec(any::<u8>(), 0..512),
        field in "[a-zA-Z0-9_]{1,16}",
        limit in 0usize..512,
    ) {
        for fmt in [Format::Json, Format::Binary] {
            let res = peek_string_field_bounded(&bytes, fmt, &field, limit);
            if bytes.len() > limit {
                let is_too_large = matches!(res, Err(Error::FrameTooLarge { .. }));
                prop_assert!(is_too_large);
            }
        }
    }

    #[test]
    fn peek_extracts_valid_json_id(
        id in "[a-zA-Z0-9_-]{1,32}",
        extra in "[a-zA-Z0-9_ -]{0,32}",
    ) {
        let payload = serde_json::json!({
            "nested": { "id": "wrong" },
            "extra": extra,
            "id": id,
        });
        let bytes = serde_json::to_vec(&payload).unwrap();
        let got = peek_string_field_bounded(&bytes, Format::Json, "id", 4096).unwrap();
        prop_assert_eq!(got, Some(id));
    }

    #[test]
    fn peek_extracts_valid_msgpack_id(
        id in "[a-zA-Z0-9_-]{1,32}",
        extra in "[a-zA-Z0-9_ -]{0,32}",
    ) {
        #[derive(serde::Serialize)]
        struct Nested<'a> {
            id: &'a str,
        }
        #[derive(serde::Serialize)]
        struct Frame<'a> {
            nested: Nested<'a>,
            extra: &'a str,
            id: &'a str,
        }
        let bytes = rmp_serde::to_vec_named(&Frame {
            nested: Nested { id: "wrong" },
            extra: &extra,
            id: &id,
        })
        .unwrap();
        let got = peek_string_field_bounded(&bytes, Format::Binary, "id", 4096).unwrap();
        prop_assert_eq!(got, Some(id));
    }
}
