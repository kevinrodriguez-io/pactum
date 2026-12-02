use std::fmt::Write;

use serde::{Deserialize, Serialize};

use crate::error::Error;

/// Parsed segment of an HTTP route template emitted into [`crate::RouteMeta`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum PathSegmentMeta {
    Static(&'static str),
    Param(&'static str),
    Wildcard(&'static str),
}

/// Owned segment of an HTTP route template for runtime OpenAPI and tooling inspection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum PathSegment {
    Static(String),
    Param(String),
    Wildcard(String),
}

/// Portable cross-framework syntax styles for parameters (`{id}`) and trailing wildcards (`{*rest}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PathStyle {
    /// `/{id}` and `/{rest}` (OpenAPI 3.1 Level 1 template).
    Brace,
    /// `/{id}` and `/{*rest}` (Axum 0.8 / `matchit`).
    BraceStar,
    /// `/{id}` and `/{rest...}` (Go 1.22+ `net/http.ServeMux`).
    BraceDots,
    /// `/{id}` and `/{rest:path}` (FastAPI / Starlette).
    BracePath,
    /// `/:id` and `/*rest` (Express 5 / Gin).
    ColonStar,
    /// `/:id` and `/*` (Fastify / Hono / Echo).
    ColonWildcard,
    /// `/<id>` and `/<path:rest>` (Flask / Werkzeug).
    Angle,
}

#[derive(Clone, Copy)]
enum SegRef<'a> {
    Static(&'a str),
    Param(&'a str),
    Wildcard(&'a str),
}

/// Parse a canonical or colon-style path template into segments.
///
/// Accepts `{id}`, `:id` for single segments and `{*rest}`, `{rest...}`, `{rest:path}`,
/// `*rest` for trailing catch-all wildcards. Rejects duplicate parameter names, unnamed
/// wildcards, or wildcards appearing before the final segment.
pub fn parse_path_template(raw: &str) -> Result<Vec<PathSegment>, String> {
    if !raw.starts_with('/') {
        return Err(format!("route path `{raw}` must start with `/`"));
    }
    if raw == "/" {
        return Ok(Vec::new());
    }

    let parts: Vec<&str> = raw[1..].split('/').collect();
    let total = parts.len();
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::with_capacity(total);

    for (idx, part) in parts.into_iter().enumerate() {
        if part.is_empty() {
            return Err(format!("route path `{raw}` contains an empty segment"));
        }
        let seg = classify_segment(part, raw)?;
        let maybe_name = match &seg {
            PathSegment::Static(_) => None,
            PathSegment::Param(n) => Some(n.clone()),
            PathSegment::Wildcard(n) => {
                if idx + 1 != total {
                    return Err(format!(
                        "wildcard segment `{part}` in `{raw}` must be the final segment"
                    ));
                }
                Some(n.clone())
            }
        };
        if let Some(name) = maybe_name {
            if !is_valid_param_name(&name) {
                return Err(format!(
                    "invalid path parameter name `{name}` in `{raw}` (use [A-Za-z0-9_]+)"
                ));
            }
            if seen.iter().any(|s| s == &name) {
                return Err(format!("duplicate path parameter `{name}` in `{raw}`"));
            }
            seen.push(name);
        }
        out.push(seg);
    }

    Ok(out)
}

fn classify_segment(part: &str, raw: &str) -> Result<PathSegment, String> {
    if let Some(inner) = part.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
        if let Some(name) = inner.strip_prefix('*') {
            return Ok(PathSegment::Wildcard(name.to_string()));
        }
        if let Some(name) = inner.strip_suffix("...") {
            return Ok(PathSegment::Wildcard(name.to_string()));
        }
        if let Some(name) = inner.strip_suffix(":path") {
            return Ok(PathSegment::Wildcard(name.to_string()));
        }
        if inner.contains(['*', ':', '{', '}', '.']) {
            return Err(format!(
                "unsupported path placeholder `{{{inner}}}` in `{raw}`"
            ));
        }
        return Ok(PathSegment::Param(inner.to_string()));
    }
    if part.contains('{') || part.contains('}') {
        return Err(format!("malformed braces in segment `{part}` of `{raw}`"));
    }
    if let Some(name) = part.strip_prefix('*') {
        if name.is_empty() {
            return Err(format!(
                "wildcard `*` in `{raw}` must be named (for example `{{*path}}`)"
            ));
        }
        return Ok(PathSegment::Wildcard(name.to_string()));
    }
    if let Some(name) = part.strip_prefix(':') {
        return Ok(PathSegment::Param(name.to_string()));
    }
    if part == "." || part == ".." {
        return Err(format!(
            "dot segment `{part}` is not allowed in route path `{raw}`"
        ));
    }
    if part.contains(['*', ':', '?', '#', '\\', '<', '>'])
        || part.bytes().any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
    {
        return Err(format!(
            "unsupported router metacharacter in segment `{part}` of `{raw}`"
        ));
    }
    Ok(PathSegment::Static(part.to_string()))
}

fn is_valid_param_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Render static segment metadata into any framework syntax preset.
pub fn render_segments(segments: &[PathSegmentMeta], style: PathStyle) -> String {
    render_iter(
        segments.iter().map(|seg| match seg {
            PathSegmentMeta::Static(s) => SegRef::Static(s),
            PathSegmentMeta::Param(n) => SegRef::Param(n),
            PathSegmentMeta::Wildcard(n) => SegRef::Wildcard(n),
        }),
        style,
    )
}

/// Render owned parsed segments into any framework syntax preset.
pub fn render_owned_segments(segments: &[PathSegment], style: PathStyle) -> String {
    render_iter(
        segments.iter().map(|seg| match seg {
            PathSegment::Static(s) => SegRef::Static(s.as_str()),
            PathSegment::Param(n) => SegRef::Param(n.as_str()),
            PathSegment::Wildcard(n) => SegRef::Wildcard(n.as_str()),
        }),
        style,
    )
}

fn render_iter<'a, I>(segments: I, style: PathStyle) -> String
where
    I: Iterator<Item = SegRef<'a>>,
{
    let mut out = String::new();
    for seg in segments {
        out.push('/');
        match seg {
            SegRef::Static(s) => out.push_str(s),
            SegRef::Param(name) => match style {
                PathStyle::Brace
                | PathStyle::BraceStar
                | PathStyle::BraceDots
                | PathStyle::BracePath => {
                    let _ = write!(out, "{{{name}}}");
                }
                PathStyle::ColonStar | PathStyle::ColonWildcard => {
                    let _ = write!(out, ":{name}");
                }
                PathStyle::Angle => {
                    let _ = write!(out, "<{name}>");
                }
            },
            SegRef::Wildcard(name) => match style {
                PathStyle::Brace => {
                    let _ = write!(out, "{{{name}}}");
                }
                PathStyle::BraceStar => {
                    let _ = write!(out, "{{*{name}}}");
                }
                PathStyle::BraceDots => {
                    let _ = write!(out, "{{{name}...}}");
                }
                PathStyle::BracePath => {
                    let _ = write!(out, "{{{name}:path}}");
                }
                PathStyle::ColonStar => {
                    let _ = write!(out, "*{name}");
                }
                PathStyle::ColonWildcard => {
                    out.push('*');
                }
                PathStyle::Angle => {
                    let _ = write!(out, "<path:{name}>");
                }
            },
        }
    }
    if out.is_empty() {
        out.push('/');
    }
    out
}

/// Build a safe client URL path from parsed route segments and positional parameter values.
///
/// Single parameters percent-encode reserved characters including `/`, preventing traversal.
/// Wildcard values preserve `/` separators across non-empty segments while rejecting `.` and `..`.
pub fn format_segments<S: AsRef<str>>(
    segments: &[PathSegmentMeta],
    args: &[S],
) -> Result<String, Error> {
    let expected = segments
        .iter()
        .filter(|seg| !matches!(seg, PathSegmentMeta::Static(_)))
        .count();
    if args.len() != expected {
        return Err(Error::Codec {
            reason: format!(
                "path expects {expected} argument(s), got {}",
                args.len()
            ),
        });
    }

    let mut out = String::new();
    let mut arg_idx = 0usize;
    for seg in segments {
        out.push('/');
        match seg {
            PathSegmentMeta::Static(s) => out.push_str(s),
            PathSegmentMeta::Param(name) => {
                let raw = args[arg_idx].as_ref();
                arg_idx += 1;
                if raw.is_empty()
                    || raw == "."
                    || raw == ".."
                    || raw.bytes().any(|b| b.is_ascii_control())
                {
                    return Err(Error::Codec {
                        reason: format!("invalid value for path parameter `{name}`"),
                    });
                }
                percent_encode_component(raw, &mut out);
            }
            PathSegmentMeta::Wildcard(name) => {
                let raw = args[arg_idx].as_ref();
                arg_idx += 1;
                let trimmed = raw.strip_prefix('/').unwrap_or(raw);
                if trimmed.is_empty()
                    || trimmed.contains('\\')
                    || trimmed.bytes().any(|b| b.is_ascii_control())
                {
                    return Err(Error::Codec {
                        reason: format!("invalid value for wildcard path parameter `{name}`"),
                    });
                }
                for (i, part) in trimmed.split('/').enumerate() {
                    if part.is_empty() || part == "." || part == ".." {
                        return Err(Error::Codec {
                            reason: format!(
                                "invalid segment `{part}` in wildcard parameter `{name}`"
                            ),
                        });
                    }
                    if i > 0 {
                        out.push('/');
                    }
                    percent_encode_component(part, &mut out);
                }
            }
        }
    }
    if out.is_empty() {
        out.push('/');
    }
    Ok(out)
}

fn percent_encode_component(input: &str, out: &mut String) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0F) as usize] as char);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_renders_all_styles() {
        let segs = parse_path_template("/api/orgs/{org_id}/files/{*filepath}").unwrap();
        assert_eq!(render_owned_segments(&segs, PathStyle::Brace), "/api/orgs/{org_id}/files/{filepath}");
        assert_eq!(render_owned_segments(&segs, PathStyle::BraceStar), "/api/orgs/{org_id}/files/{*filepath}");
        assert_eq!(render_owned_segments(&segs, PathStyle::BraceDots), "/api/orgs/{org_id}/files/{filepath...}");
        assert_eq!(render_owned_segments(&segs, PathStyle::BracePath), "/api/orgs/{org_id}/files/{filepath:path}");
        assert_eq!(render_owned_segments(&segs, PathStyle::ColonStar), "/api/orgs/:org_id/files/*filepath");
        assert_eq!(render_owned_segments(&segs, PathStyle::ColonWildcard), "/api/orgs/:org_id/files/*");
        assert_eq!(render_owned_segments(&segs, PathStyle::Angle), "/api/orgs/<org_id>/files/<path:filepath>");

        // Accepts colon input too and canonicalizes cleanly.
        let colon_segs = parse_path_template("/users/:user_id/*rest").unwrap();
        assert_eq!(render_owned_segments(&colon_segs, PathStyle::BraceStar), "/users/{user_id}/{*rest}");
    }

    #[test]
    fn rejects_invalid_paths_and_formats_safely() {
        assert!(parse_path_template("/files/{*a}/tail").is_err());
        assert!(parse_path_template("/orgs/{id}/users/{id}").is_err());
        assert!(parse_path_template("/files/*").is_err());
        assert!(parse_path_template("no-leading-slash").is_err());

        let meta = &[
            PathSegmentMeta::Static("orgs"),
            PathSegmentMeta::Param("org_id"),
            PathSegmentMeta::Static("files"),
            PathSegmentMeta::Wildcard("path"),
        ];
        assert_eq!(
            format_segments(meta, &["a/b", "2026/Q1 report.pdf"]).unwrap(),
            "/orgs/a%2Fb/files/2026/Q1%20report.pdf"
        );
        assert!(format_segments(meta, &["..", "ok"]).is_err());
        assert!(format_segments(meta, &["acme", "../etc/passwd"]).is_err());
        assert!(format_segments(meta, &["only-one"]).is_err());
    }
}
