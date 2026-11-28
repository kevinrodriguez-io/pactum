# Types, Codecs, Envelopes & Schemas

## Commands, bodies, views, events

All contract types are ordinary annotated Rust structs and enums:

- **WebSocket commands:** an enum with `#[reply(Type)]` on each variant (verified at compile time). Pass `#[export(reply_enum = PeerReply)]` to generate a deduplicated reply enum automatically.
- **Correlated WebSocket envelopes (opt-in):** `wire::ClientEnvelope<C>` (`{ id, command }`) and `wire::ServerEnvelope<R, E>` (`Reply`, `Event`, `Error { id, code, reason, issues }`).
- **HTTP:** a body struct and a response struct, listed in `wire::contract! { operations: [ op(Body) -> View @ POST "/path" = 201 ] }`. `@ METHOD "/path" = status` emits a typed `Endpoint` enum (`Endpoint::Op.path()` / `.route()` in Rust, `route_of(Endpoint)` -> `WireRoute` over UniFFI) alongside `contract_operations()` and OpenAPI 3.1 paths.
- **Events:** an enum the host encodes for server pushes.

Serde chooses the on-wire shape (`tag`, `rename_all`, `rename`). For internally tagged enums, put `#[serde(rename_all = "camelCase")]` on **each struct variant** so fields rename; enum-level `rename_all` renames variants only. `FieldIssue.field` and schemas automatically reflect the wire names.

## Encode / decode

```rust
wire::encode(value, WireFormat::Binary, max_frame_bytes)?;
wire::decode::<T>(bytes, WireFormat::Json, max_frame_bytes)?;
wire::decode_with::<T>(bytes, WireFormat::Json, max_frame_bytes, &ctx)?;
```

- `WireFormat::Binary` — MessagePack named maps (`rmp_serde::to_vec_named`). Unknown fields ignored; `#[serde(default)]` covers fields older peers omit.
- `WireFormat::Json` — UTF-8 JSON with the same serde attributes (`json` feature).
- `peek_string_field(bytes, format, "id")` — read one top-level string without validating the rest.

`#[export]` (or `#[export(max_frame_bytes = 65_536)]`) emits `decode_*`, `encode_*`, `decode_*_with`, `encode_*_with`, plus `*_host` (UniFFI) and `*_napi` (NAPI). Command enums also emit `*_catalog` and `*_catalog_host`. Applied to a pure `pub fn`, `#[export]` is recommended when targeting Node.js NAPI, `WireError` bridging, or optional `uniffi` feature-gating (direct `#[uniffi::export]` also works alongside `wire::setup_uniffi!()` for UniFFI-only crates; see [business-logic.md](business-logic.md)). Use `wire::validate_model` / `wire::validate_model_with` to normalize and validate drafts without byte serialization.

## `wire::contract!`, IDL, JSON Schema & OpenAPI 3.1

`wire::contract!` generates `Endpoint` (when HTTP routes are declared), `route_of`, `contract_catalog()`, `contract_operations()`, `contract_idl_json()`, `contract_json_schema()` (Draft 2020-12 `$defs` with `pattern` and `x-wire-*`), `contract_openapi_json()` (OpenAPI 3.1.0), and `contract_agent_tools_json()` (plus `*_host` / `*_napi` exports).

Use `cargo wire schema` / `cargo wire openapi` / `cargo wire diff` to render or diff IDL snapshots in CI.
