//! Real Pactum demo contract compiled to `wasm32-unknown-unknown` for the website playground.
//! Strictly zero-IO: runs real `Normalize`, `Validate`, `ScopedValidate`, `AsyncValidate`,
//! JSON/MessagePack codecs, and contract schema/client renderers directly in the browser.
#![allow(unexpected_cfgs)]

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

use pactum::{contract, define_rule, export, Error, FieldIssue, Format, Model, Normalize};
use serde::{Deserialize, Serialize};

#[cfg(target_arch = "wasm32")]
mod wasm_abi;

define_rule! {
    pub rule handle: String => [
        norm(trim, lowercase),
        check(string(min = 2, max = 32), charset("a-z0-9_-")),
    ];

    pub rule tag: String => [
        norm(trim, lowercase),
        check(slug, string(min = 1, max = 24)),
    ];
}

#[export]
pub trait DemoBookingStore {
    async fn reach_available(&self, reach_at: &str) -> Result<bool, Error>;
}

#[export(
    scope(server, resolver = DemoBookingStore),
    scope(client)
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
#[constraint(
    self.end_at_ms > self.start_at_ms,
    code = "INVALID_WINDOW",
    field = "endAtMs",
    reason = "end time must be after start time"
)]
pub struct CreateBookingBody {
    #[check(rule = handle)]
    pub host_handle: String,
    #[norm(trim)]
    #[check(
        any(email, phone),
        resolve(
            server::reach_available,
            code = "EMAIL_TAKEN",
            reason = "an account with this email already exists"
        )
    )]
    pub reach_at: String,
    #[check(list(max = 5, unique), each(rule = tag))]
    pub tags: Vec<String>,
    pub start_at_ms: i64,
    pub end_at_ms: i64,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct BookingView {
    pub id: i64,
    pub host_handle: String,
}

#[export]
pub fn wip_remaining(doing_count: u32) -> u32 {
    3u32.saturating_sub(doing_count)
}

contract! {
    name: "bookings",
    operations: [
        create_booking(CreateBookingBody) -> BookingView
            @ POST "/api/bookings" = 201 errors [409],
    ],
    models: [CreateBookingBody, BookingView],
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlaygroundRequest {
    scope: String,
    host_handle: String,
    reach_at: String,
    tags: Vec<String>,
    start_at_ms: i64,
    end_at_ms: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PlaygroundResponse {
    ok: bool,
    normalized: CreateBookingBody,
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    issues: Vec<FieldIssue>,
    json_bytes: Option<usize>,
    msgpack_bytes: Option<usize>,
    msgpack_hex: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ArtifactsResponse {
    openapi: String,
    typescript_client: String,
    json_schema: String,
    agent_tools: String,
}

fn noop_waker() -> Waker {
    unsafe fn clone(_: *const ()) -> RawWaker {
        RawWaker::new(std::ptr::null(), &VTABLE)
    }
    unsafe fn noop(_: *const ()) {}
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    // SAFETY: vtable functions are pure no-ops that never dereference the null data pointer.
    unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
}

fn poll_ready<F: Future>(fut: F) -> F::Output {
    let waker = noop_waker();
    let mut cx = Context::from_waker(&waker);
    let mut fut = std::pin::pin!(fut);
    match Pin::as_mut(&mut fut).poll(&mut cx) {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("demo resolver future must resolve synchronously"),
    }
}

fn to_hex_preview(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 3);
    for (idx, b) in bytes.iter().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

pub fn evaluate_pipeline_json<R: DemoBookingStore + Sync>(input_json: &str, resolver: &R) -> String {
    let req: PlaygroundRequest = match serde_json::from_str(input_json) {
        Ok(req) => req,
        Err(err) => {
            return serde_json::json!({
                "ok": false,
                "code": "CODEC",
                "reason": err.to_string(),
                "issues": [],
                "normalized": null,
                "jsonBytes": null,
                "msgpackBytes": null,
                "msgpackHex": null
            })
            .to_string();
        }
    };

    let draft = CreateBookingBody {
        host_handle: req.host_handle,
        reach_at: req.reach_at,
        tags: req.tags,
        start_at_ms: req.start_at_ms,
        end_at_ms: req.end_at_ms,
    };

    let mut normalized = draft.clone();
    normalized.normalize();

    let validated = if req.scope == "server" {
        poll_ready(validate_create_booking_body_server_async(draft, resolver))
    } else {
        validate_create_booking_body_client(draft)
    };

    let resp = match validated {
        Ok(valid) => {
            let json_encoded = encode_create_booking_body(valid.clone(), Format::Json).ok();
            let msgpack_encoded = encode_create_booking_body(valid.clone(), Format::Binary).ok();
            PlaygroundResponse {
                ok: true,
                normalized: valid,
                code: None,
                reason: None,
                issues: Vec::new(),
                json_bytes: json_encoded.as_ref().map(Vec::len),
                msgpack_bytes: msgpack_encoded.as_ref().map(Vec::len),
                msgpack_hex: msgpack_encoded.as_deref().map(to_hex_preview),
            }
        }
        Err(err) => PlaygroundResponse {
            ok: false,
            normalized,
            code: Some(err.code().to_string()),
            reason: Some(err.reason().to_string()),
            issues: err.issues().to_vec(),
            json_bytes: None,
            msgpack_bytes: None,
            msgpack_hex: None,
        },
    };

    serde_json::to_string(&resp).unwrap_or_else(|_| "{}".to_string())
}

pub fn render_artifacts_json() -> String {
    let resp = ArtifactsResponse {
        openapi: contract_openapi_json().unwrap_or_default(),
        typescript_client: contract_typescript_client().unwrap_or_default(),
        json_schema: contract_json_schema().unwrap_or_default(),
        agent_tools: contract_agent_tools_json().unwrap_or_default(),
    };
    serde_json::to_string(&resp).unwrap_or_else(|_| "{}".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MemoryStore;

    #[pactum::async_trait]
    impl DemoBookingStore for MemoryStore {
        async fn reach_available(&self, reach_at: &str) -> Result<bool, Error> {
            let lower = reach_at.to_ascii_lowercase();
            Ok(lower != "taken@acme.dev" && lower != "admin@pactum.dev")
        }
    }

    #[test]
    fn evaluates_all_four_playground_presets_faithfully() {
        let valid_raw = serde_json::json!({
            "scope": "client",
            "hostHandle": "alice_dev",
            "reachAt": "alice@example.com",
            "tags": ["rust", "wasm", "api"],
            "startAtMs": 1765000000000_i64,
            "endAtMs": 1765003600000_i64
        })
        .to_string();
        let valid: serde_json::Value =
            serde_json::from_str(&evaluate_pipeline_json(&valid_raw, &MemoryStore)).unwrap();
        assert_eq!(valid["ok"], true);
        assert!(valid["msgpackBytes"].as_u64().unwrap() < valid["jsonBytes"].as_u64().unwrap());
        assert!(!valid["msgpackHex"].as_str().unwrap().is_empty());

        let norm_raw = serde_json::json!({
            "scope": "client",
            "hostHandle": "  Alice_Dev  ",
            "reachAt": "  alice@example.com ",
            "tags": [" Rust ", " Web-API ", " rust "],
            "startAtMs": 1765000000000_i64,
            "endAtMs": 1765003600000_i64
        })
        .to_string();
        let norm: serde_json::Value =
            serde_json::from_str(&evaluate_pipeline_json(&norm_raw, &MemoryStore)).unwrap();
        assert_eq!(norm["ok"], false);
        assert_eq!(norm["normalized"]["hostHandle"], "alice_dev");
        assert_eq!(norm["normalized"]["reachAt"], "alice@example.com");
        assert_eq!(
            norm["normalized"]["tags"],
            serde_json::json!(["rust", "web-api", "rust"])
        );

        let constraint_raw = serde_json::json!({
            "scope": "client",
            "hostHandle": "a",
            "reachAt": "not-an-email",
            "tags": ["valid-tag", "Bad Tag!"],
            "startAtMs": 1765003600000_i64,
            "endAtMs": 1765000000000_i64
        })
        .to_string();
        let constraint: serde_json::Value =
            serde_json::from_str(&evaluate_pipeline_json(&constraint_raw, &MemoryStore)).unwrap();
        assert_eq!(constraint["ok"], false);
        let codes: Vec<&str> = constraint["issues"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|i| i["code"].as_str())
            .collect();
        assert!(codes.contains(&"INVALID_WINDOW"), "codes: {codes:?}");

        let server_raw = serde_json::json!({
            "scope": "server",
            "hostHandle": "alice_dev",
            "reachAt": "taken@acme.dev",
            "tags": ["rust", "server"],
            "startAtMs": 1765000000000_i64,
            "endAtMs": 1765003600000_i64
        })
        .to_string();
        let server: serde_json::Value =
            serde_json::from_str(&evaluate_pipeline_json(&server_raw, &MemoryStore)).unwrap();
        assert_eq!(server["ok"], false);
        assert_eq!(server["issues"][0]["field"], "reachAt");
        assert_eq!(server["issues"][0]["code"], "EMAIL_TAKEN");
    }

    #[test]
    fn renders_all_four_contract_artifacts() {
        let out: serde_json::Value = serde_json::from_str(&render_artifacts_json()).unwrap();
        let openapi: serde_json::Value =
            serde_json::from_str(out["openapi"].as_str().unwrap()).unwrap();
        assert_eq!(openapi["openapi"], "3.1.0");
        let schema: serde_json::Value =
            serde_json::from_str(out["jsonSchema"].as_str().unwrap()).unwrap();
        assert!(schema["$defs"]["CreateBookingBody"].is_object());
        let tools: serde_json::Value =
            serde_json::from_str(out["agentTools"].as_str().unwrap()).unwrap();
        assert!(tools.as_array().is_some_and(|a| !a.is_empty()));
        assert!(out["typescriptClient"]
            .as_str()
            .unwrap()
            .contains("createClient"));
    }
}
