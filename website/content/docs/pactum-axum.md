---
title: Rust Axum Host Adapter (pactum-axum)
description: Compile-time typed Axum 0.8 routing, strict Content-Type enforcement, RFC 9110 JSON/MessagePack negotiation, validated extractors, and PactumError responses.
section: Hosts & Clients
order: 13
keywords:
  - pactum-axum
  - axum 0.8 typed routes rust
  - opinput pactumrouterext pactumerror
  - messagepack json content negotiation axum
---

`pactum-axum` is an **opt-in Axum 0.8 host adapter** that connects `pactum::contract!` operations to Axum routers with compile-time method, path, body, params, query, headers, response, and status checks.

> **Hard boundary:** Add `pactum-axum` only to your Axum backend crate—**never** to `*-contract` or `*-logic` crates (`cargo pactum check` explicitly bans `pactum-axum` in contract and logic crates).

## Installation

```toml
[dependencies]
axum = "0.8"
pactum-axum = "0.8"
contacts-contract = { path = "../contract" }
```

Feature flags mirror `pactum-core`:
- Default: `json` + `msgpack`
- JSON only: `default-features = false, features = ["json"]` (zero `rmp-serde` dependency)
- MessagePack only: `default-features = false, features = ["msgpack"]`

## Compile-Time Typed Routing (`PactumRouterExt`)

```rust
use axum::{extract::State, Router};
use contacts_contract::{contract_openapi_json, ops, ContactView};
use pactum_axum::{OpInput, PactumError, PactumRouterExt};

let router = Router::new()
    .pactum_route::<ops::ListContacts, _, _>(list_contacts)
    .pactum_route::<ops::CreateContact, _, _>(create_contact)
    .pactum_route::<ops::DeleteContact, _, _>(delete_contact)
    .pactum_openapi("/openapi.json", contract_openapi_json)
    .with_state(app);

async fn create_contact(
    State(app): State<App>,
    OpInput { body: input, .. }: OpInput<ops::CreateContact>,
) -> Result<ContactView, PactumError> {
    // Method (POST), path (/api/contacts), body (CreateContactBody),
    // response (ContactView), and status (201) are enforced at compile time.
    Ok(app.insert_contact(input)?)
}
```

- **`pactum_route::<ops::Foo, _, _>(handler)`:** Binds `Op::ROUTE.path` and `Op::ROUTE.method`, negotiates JSON/MessagePack encoding, enforces `Op::Response` at compile time, and responds with `Op::ROUTE.status`.
- **`pactum_route_with_max_frame_bytes::<ops::Foo, _, _>(limit, handler)`:** Overrides the response encoding frame size limit for a single route.
- **`pactum_openapi(path, contract_openapi_json)`:** Mounts a cached `GET` endpoint serving `application/json` (rendered once via `OnceLock`).
- **Model name safety:** Operations live under `ops::*`, so `health() -> Health` never shadows the `Health` struct. Returning the wrong model type or accessing `.body` fields on a bodyless operation fails to compile.
- **Bodyless statuses (`1xx`, `204`, `304`) or `()` responses:** Values are still normalized and validated, and emitted with an empty body and no `Content-Type` header per RFC 9110.

## Extractor Reference

| Extractor | Purpose |
|---|---|
| `OpInput<Op>` | Validated `{ body, params, query, headers, format }` bundle for `Op` (skips `()` clauses with zero overhead) |
| `OpInputScoped<Scope, Op>` | Same as `OpInput`, running `ScopedValidate<Scope>` (e.g., `pactum::Server`) |
| `OpInputAsync<R, Scope, Op>` | Same as `OpInput`, pulling resolver `R: FromRef<S>` from Axum state and running `AsyncValidate<R, Scope>` |
| `Pactum<T, MAX_BYTES>` | Body-only JSON/MessagePack decode + normalize + validate (without binding an `Op`) |
| `PactumScoped<Scope, T, MAX_BYTES>` | Body-only decode with `ScopedValidate<Scope>` |
| `PactumAsync<R, Scope, T, MAX_BYTES>` | Body-only decode with `AsyncValidate<R, Scope>` using `R: FromRef<S>` |
| `PactumPath<T>` | Path params extractor; matches exact keys first, then normalized keys (e.g., `{org_id}` → `orgId`) |
| `PactumQuery<T>` | Query extractor; supports repeated keys (`?tags=rust&tags=axum`) for `Vec<T>` / `Option<Vec<T>>` |
| `PactumHeaders<T>` | Case-insensitive HTTP header extractor; supports scalar and multi-value headers |
| `NegotiatedFormat` | Infallible extractor returning the negotiated outgoing `Format` |

## Content-Type Enforcement & RFC 9110 Negotiation

- **Request `Content-Type` (`parse_request_content_type`):** Body extractors strictly require a single `Content-Type` header matching an enabled wire format (`application/json` / `application/*+json` for `json`, or `application/{msgpack,x-msgpack,vnd.msgpack}` for `msgpack`). Missing, duplicate, or unsupported media types (including `text/plain`) return **`415 Unsupported Media Type`** to prevent CSRF/CORS simple-request bypasses.
- **Response `Accept` (`response_format`):** Evaluates all `Accept` headers per RFC 9110 §12.5.1, honoring explicit `q=0` exclusions, media-range specificity (`exact > application/* > */*`), and compiled-in codec features. Exact ties fall back to the request's `Content-Type`.

## Error Mapping (`PactumError`)

`PactumError` encodes `{ code, reason, issues }` in the negotiated wire format (`JSON` or `MessagePack`):

| Source / Constructor | HTTP Status | `code` |
|---|---|---|
| `Error::Invalid` | `422 Unprocessable Entity` | `err.code` |
| `Error::FrameTooLarge` | `413 Payload Too Large` | `"FRAME_TOO_LARGE"` |
| `Error::Codec` | `400 Bad Request` | `"CODEC"` |
| `Error::Host` | `503 Service Unavailable` | `err.code` |
| `PactumError::unsupported_media_type(...)` | `415 Unsupported Media Type` | `"UNSUPPORTED_MEDIA_TYPE"` |
| `PactumError::bad_request(code, reason)` | `400 Bad Request` | `code` |
| `PactumError::unauthorized(reason)` | `401 Unauthorized` | `"UNAUTHORIZED"` |
| `PactumError::forbidden(reason)` | `403 Forbidden` | `"FORBIDDEN"` |
| `PactumError::not_found(reason)` | `404 Not Found` | `"NOT_FOUND"` |
| `PactumError::conflict(reason)` | `409 Conflict` | `"CONFLICT"` |
| `PactumError::internal(reason)` | `500 Internal Server Error` | `"INTERNAL"` |

Non-`PactumError` Axum extractor rejections pass through `OpFailure::Raw(Response)` untouched, preserving headers such as `WWW-Authenticate`, `Retry-After`, and `Location`.

See [`examples/contacts/backend-axum`](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/contacts/backend-axum) for a complete runnable server using `pactum-axum`.
