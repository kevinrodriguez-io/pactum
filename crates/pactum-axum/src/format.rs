use std::convert::Infallible;

use axum::extract::FromRequestParts;
use axum::http::header::{ACCEPT, CONTENT_TYPE};
use axum::http::request::Parts;
use axum::http::HeaderMap;
use pactum_core::Format;

/// MIME type for UTF-8 JSON wire payloads.
pub const CONTENT_TYPE_JSON: &str = "application/json";

/// MIME type for MessagePack (`Format::Binary`) wire payloads.
pub const CONTENT_TYPE_MSGPACK: &str = "application/msgpack";

fn is_msgpack_media(media_type: &str) -> bool {
    matches!(
        media_type.trim().to_ascii_lowercase().as_str(),
        "application/msgpack" | "application/x-msgpack" | "application/vnd.msgpack"
    )
}

fn is_json_media(media_type: &str) -> bool {
    let lower = media_type.trim().to_ascii_lowercase();
    lower == "application/json" || lower.ends_with("+json")
}

/// Detect the incoming request wire format from `Content-Type` (defaults to [`Format::Json`]).
#[must_use]
pub fn request_format(headers: &HeaderMap) -> Format {
    let Some(raw) = headers.get(CONTENT_TYPE).and_then(|v| v.to_str().ok()) else {
        return Format::Json;
    };
    let media = raw.split(';').next().unwrap_or(raw);
    if is_msgpack_media(media) {
        Format::Binary
    } else {
        Format::Json
    }
}

fn parse_q_value(params: &str) -> f32 {
    for part in params.split(';') {
        let trimmed = part.trim();
        if let Some(rest) = trimmed
            .strip_prefix("q=")
            .or_else(|| trimmed.strip_prefix("Q="))
        {
            if let Ok(q) = rest.trim().parse::<f32>() {
                if q.is_finite() {
                    return q.clamp(0.0, 1.0);
                }
            }
        }
    }
    1.0
}

/// Negotiate the outgoing response wire format from `Accept` (falling back to [`request_format`]).
#[must_use]
pub fn response_format(headers: &HeaderMap) -> Format {
    let Some(raw) = headers.get(ACCEPT).and_then(|v| v.to_str().ok()) else {
        return request_format(headers);
    };

    let mut best_msgpack: Option<f32> = None;
    let mut best_json: Option<f32> = None;
    let mut has_wildcard = false;

    for item in raw.split(',') {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (media, params) = match trimmed.split_once(';') {
            Some((m, p)) => (m.trim(), p),
            None => (trimmed, ""),
        };
        let q = parse_q_value(params);
        if q <= 0.0 {
            continue;
        }
        if is_msgpack_media(media) {
            best_msgpack = Some(best_msgpack.map_or(q, |cur| cur.max(q)));
        } else if is_json_media(media) {
            best_json = Some(best_json.map_or(q, |cur| cur.max(q)));
        } else if media == "*/*" || media.eq_ignore_ascii_case("application/*") {
            has_wildcard = true;
        }
    }

    match (best_msgpack, best_json) {
        (Some(mq), Some(jq)) => {
            if mq > jq {
                Format::Binary
            } else {
                Format::Json
            }
        }
        (Some(_), None) => Format::Binary,
        (None, Some(_)) => Format::Json,
        (None, None) => {
            if has_wildcard {
                request_format(headers)
            } else {
                Format::Json
            }
        }
    }
}

/// Return the HTTP `Content-Type` header string for `format`.
#[must_use]
pub const fn content_type_for(format: Format) -> &'static str {
    match format {
        Format::Json => CONTENT_TYPE_JSON,
        Format::Binary => CONTENT_TYPE_MSGPACK,
    }
}

/// Axum extractor exposing the negotiated response [`Format`] for the current request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NegotiatedFormat(pub Format);

impl<S: Send + Sync> FromRequestParts<S> for NegotiatedFormat {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(response_format(&parts.headers)))
    }
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    #[test]
    fn negotiates_json_and_msgpack_cleanly() {
        let mut h = HeaderMap::new();
        assert_eq!(request_format(&h), Format::Json);
        assert_eq!(response_format(&h), Format::Json);

        h.insert(CONTENT_TYPE, HeaderValue::from_static("application/msgpack"));
        assert_eq!(request_format(&h), Format::Binary);
        assert_eq!(response_format(&h), Format::Binary);

        h.insert(ACCEPT, HeaderValue::from_static("application/json"));
        assert_eq!(response_format(&h), Format::Json);

        h.insert(
            ACCEPT,
            HeaderValue::from_static("application/json;q=0.5, application/msgpack;q=0.9"),
        );
        assert_eq!(response_format(&h), Format::Binary);

        h.insert(ACCEPT, HeaderValue::from_static("application/msgpack;q=0, */*;q=0.8"));
        assert_eq!(response_format(&h), Format::Binary); // wildcard falls back to request_format
    }
}
