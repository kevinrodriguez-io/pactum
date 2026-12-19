use std::convert::Infallible;

use axum::extract::FromRequestParts;
use axum::http::header::{ACCEPT, CONTENT_TYPE};
use axum::http::request::Parts;
use axum::http::HeaderMap;
use pactum_core::Format;

use crate::error::PactumError;

/// MIME type for UTF-8 JSON wire payloads.
pub const CONTENT_TYPE_JSON: &str = "application/json";

/// MIME type for MessagePack (`Format::Binary`) wire payloads.
pub const CONTENT_TYPE_MSGPACK: &str = "application/msgpack";

const fn default_format() -> Format {
    if cfg!(feature = "json") {
        Format::Json
    } else {
        Format::Binary
    }
}

fn is_msgpack_media(media_type: &str) -> bool {
    matches!(
        media_type.trim().to_ascii_lowercase().as_str(),
        "application/msgpack" | "application/x-msgpack" | "application/vnd.msgpack"
    )
}

fn is_json_media(media_type: &str) -> bool {
    let lower = media_type.trim().to_ascii_lowercase();
    lower == "application/json"
        || (lower.starts_with("application/")
            && lower.ends_with("+json")
            && lower.len() > "application/+json".len())
}

/// Strictly parse and validate the incoming request `Content-Type` header for body-carrying endpoints.
///
/// Requires a single valid `Content-Type` matching an enabled Pactum wire format
/// (`application/json` / `application/*+json` under feature `json`, or
/// `application/{msgpack,x-msgpack,vnd.msgpack}` under feature `msgpack`).
/// Rejects missing, duplicate, or unsupported media types (such as `text/plain`) with
/// `415 Unsupported Media Type` to prevent CSRF/CORS simple-request bypasses.
pub fn parse_request_content_type(headers: &HeaderMap) -> Result<Format, PactumError> {
    let mut iter = headers.get_all(CONTENT_TYPE).iter();
    let Some(first) = iter.next() else {
        return Err(PactumError::unsupported_media_type(
            "missing Content-Type header",
        ));
    };
    if iter.next().is_some() {
        return Err(PactumError::unsupported_media_type(
            "multiple Content-Type headers are not allowed",
        ));
    }
    let raw = first
        .to_str()
        .map_err(|_| PactumError::unsupported_media_type("invalid Content-Type header"))?;
    let media = raw.split(';').next().unwrap_or(raw).trim();
    if cfg!(feature = "msgpack") && is_msgpack_media(media) {
        return Ok(Format::Binary);
    }
    if cfg!(feature = "json") && is_json_media(media) {
        return Ok(Format::Json);
    }
    Err(PactumError::unsupported_media_type(format!(
        "unsupported Content-Type `{media}`"
    )))
}

/// Best-effort detection of the incoming request wire format from `Content-Type`.
///
/// Falls back to the crate's default enabled format (`Format::Json` when `json` is enabled,
/// otherwise `Format::Binary`). Body extractors use [`parse_request_content_type`] instead
/// to strictly enforce `415 Unsupported Media Type`.
#[must_use]
pub fn request_format(headers: &HeaderMap) -> Format {
    let Some(raw) = headers.get(CONTENT_TYPE).and_then(|v| v.to_str().ok()) else {
        return default_format();
    };
    let media = raw.split(';').next().unwrap_or(raw).trim();
    if cfg!(feature = "msgpack") && is_msgpack_media(media) {
        Format::Binary
    } else if cfg!(feature = "json") && is_json_media(media) {
        Format::Json
    } else {
        default_format()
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

fn update_max(slot: &mut Option<f32>, q: f32) {
    *slot = Some(slot.map_or(q, |cur| cur.max(q)));
}

/// Negotiate the outgoing response wire format from all `Accept` headers per RFC 9110 §12.5.1.
///
/// Respects explicit `q=0` exclusions, media-range specificity (`exact > application/* > */*`),
/// multiple `Accept` headers, and compiled-in codec features (`json` / `msgpack`). Exact ties
/// fall back to [`request_format`].
#[must_use]
pub fn response_format(headers: &HeaderMap) -> Format {
    let mut saw_any_range = false;
    let mut explicit_json: Option<f32> = None;
    let mut explicit_msgpack: Option<f32> = None;
    let mut app_wildcard: Option<f32> = None;
    let mut any_wildcard: Option<f32> = None;

    for val in headers.get_all(ACCEPT) {
        let Ok(raw) = val.to_str() else {
            continue;
        };
        for item in raw.split(',') {
            let trimmed = item.trim();
            if trimmed.is_empty() {
                continue;
            }
            saw_any_range = true;
            let (media, params) = match trimmed.split_once(';') {
                Some((m, p)) => (m.trim(), p),
                None => (trimmed, ""),
            };
            let q = parse_q_value(params);
            if is_msgpack_media(media) {
                update_max(&mut explicit_msgpack, q);
            } else if is_json_media(media) {
                update_max(&mut explicit_json, q);
            } else if media.eq_ignore_ascii_case("application/*") {
                update_max(&mut app_wildcard, q);
            } else if media == "*/*" {
                update_max(&mut any_wildcard, q);
            }
        }
    }

    if !saw_any_range {
        return request_format(headers);
    }

    let eff_json = if cfg!(feature = "json") {
        explicit_json
            .or(app_wildcard)
            .or(any_wildcard)
            .filter(|&q| q > 0.0)
    } else {
        None
    };
    let eff_msgpack = if cfg!(feature = "msgpack") {
        explicit_msgpack
            .or(app_wildcard)
            .or(any_wildcard)
            .filter(|&q| q > 0.0)
    } else {
        None
    };

    match (eff_json, eff_msgpack) {
        (Some(jq), Some(mq)) => {
            if (mq - jq).abs() < f32::EPSILON {
                request_format(headers)
            } else if mq > jq {
                Format::Binary
            } else {
                Format::Json
            }
        }
        (Some(_), None) => Format::Json,
        (None, Some(_)) => Format::Binary,
        (None, None) => default_format(),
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
    use axum::http::{HeaderValue, StatusCode};

    use super::*;

    #[test]
    fn parse_request_content_type_enforces_strict_media_types() {
        let mut h = HeaderMap::new();
        assert_eq!(
            parse_request_content_type(&h).unwrap_err().status,
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );

        h.insert(CONTENT_TYPE, HeaderValue::from_static("text/plain"));
        assert_eq!(
            parse_request_content_type(&h).unwrap_err().status,
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );

        h.insert(CONTENT_TYPE, HeaderValue::from_static("application/xml"));
        assert_eq!(
            parse_request_content_type(&h).unwrap_err().status,
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );

        h.insert(CONTENT_TYPE, HeaderValue::from_static("foo+json"));
        assert_eq!(
            parse_request_content_type(&h).unwrap_err().status,
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );

        h.insert(CONTENT_TYPE, HeaderValue::from_static("text/foo+json"));
        assert_eq!(
            parse_request_content_type(&h).unwrap_err().status,
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );

        #[cfg(feature = "json")]
        {
            h.insert(
                CONTENT_TYPE,
                HeaderValue::from_static("application/json; charset=utf-8"),
            );
            assert_eq!(parse_request_content_type(&h).unwrap(), Format::Json);

            h.insert(
                CONTENT_TYPE,
                HeaderValue::from_static("application/problem+json"),
            );
            assert_eq!(parse_request_content_type(&h).unwrap(), Format::Json);
        }

        #[cfg(feature = "msgpack")]
        {
            h.insert(CONTENT_TYPE, HeaderValue::from_static("application/msgpack"));
            assert_eq!(parse_request_content_type(&h).unwrap(), Format::Binary);
        }

        #[cfg(not(feature = "msgpack"))]
        {
            h.insert(CONTENT_TYPE, HeaderValue::from_static("application/msgpack"));
            assert_eq!(
                parse_request_content_type(&h).unwrap_err().status,
                StatusCode::UNSUPPORTED_MEDIA_TYPE
            );
        }
    }

    #[cfg(all(feature = "json", feature = "msgpack"))]
    #[test]
    fn negotiates_json_and_msgpack_per_rfc_9110() {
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

        // Explicit q=0 excludes application/msgpack; */* matches application/json.
        h.insert(
            ACCEPT,
            HeaderValue::from_static("application/msgpack;q=0, */*;q=0.8"),
        );
        assert_eq!(response_format(&h), Format::Json);

        // Higher-quality wildcard beats lower-quality explicit msgpack.
        h.insert(
            ACCEPT,
            HeaderValue::from_static("application/msgpack;q=0.1, */*;q=1.0"),
        );
        assert_eq!(response_format(&h), Format::Json);

        // Multiple Accept headers are all inspected.
        h.remove(ACCEPT);
        h.append(ACCEPT, HeaderValue::from_static("text/html"));
        h.append(ACCEPT, HeaderValue::from_static("application/msgpack"));
        assert_eq!(response_format(&h), Format::Binary);
    }
}
