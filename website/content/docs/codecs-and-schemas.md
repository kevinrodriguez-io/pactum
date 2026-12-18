---
title: Codecs, Envelopes & Schemas
description: Dual MessagePack and JSON codecs, feature isolation, streaming pre-decode peeking, WebSocket envelopes, and generated schema renderers.
section: Core Concepts
order: 8
keywords:
  - rust messagepack json dual codec
  - rust openapi 3.1 json schema codegen
  - websocket clientenvelope serverenvelope rust
  - streaming peek_string_field rust
  - contract_typescript contract_idl_json
---

Every `#[export]` model gets symmetric encode/decode helpers in Rust, UniFFI (`*_host`), and Node.js NAPI (`*_napi`), backed by `pactum-core`.

## Dual-Format Wire Codecs

```rust
pactum::encode(value, Format::Binary, max_frame_bytes)?;
pactum::decode::<CreateBookingBody>(bytes, Format::Json, max_frame_bytes)?;
pactum::decode_with::<CreateBookingBody>(bytes, Format::Json, max_frame_bytes, &ctx)?;

// Scoped sync codecs (`Server`, `Client`, or custom ZST)
pactum::encode_scoped::<pactum::Client, _>(value, Format::Json, max_frame_bytes)?;
pactum::decode_scoped::<pactum::Server, CreateUserBody>(bytes, Format::Json, max_frame_bytes)?;

// Host-resolved async decode
pactum::decode_async_in::<pactum::Server, CreateUserBody, _>(
    bytes,
    Format::Json,
    max_frame_bytes,
    &resolver,
).await?;
```

- **`Format::Binary` (MessagePack named maps):** Uses `rmp_serde::to_vec_named`. Unknown fields are ignored; pair with `#[serde(default)]` for backwards/forwards schema evolution. Enforces a `128`-level depth limit, rejects trailing bytes after the root value, and bounds memory allocation via `LimitedWriter` before materializing oversized frames.
- **`Format::Json` (UTF-8 JSON):** Uses exact `serde` attributes (`rename_all`, `rename`, `tag`, `content`, `untagged`, `flatten`, `transparent`, `skip`).
- **Feature isolation:** Both `json` and `msgpack` are enabled by default on `pactum` and `pactum-core`:
  - `--no-default-features --features msgpack`: zero `serde_json` dependency.
  - `--no-default-features --features json`: zero `rmp-serde` dependency.
  - `--no-default-features`: validation & catalog primitives only.

## Pre-Decode Streaming Inspection

Extract a top-level string field (such as a correlation `id` or routing key) without allocating a full AST or validating the rest of the frame:

```rust
// Enforces DEFAULT_PEEK_MAX_BYTES (512 KiB) and rejects duplicate target keys
let request_id = pactum::peek_string_field(bytes, Format::Json, "id")?;

// Or specify an explicit frame-size limit
let request_id = pactum::peek_string_field_bounded(bytes, Format::Binary, "id", 65_536)?;
```

## Opt-In WebSocket Envelopes

For correlated request/reply WebSocket sessions with server-pushed events, `pactum` provides:

- `pactum::ClientEnvelope<C>`: `{ id, command }`
- `pactum::ServerEnvelope<R, E>`: `Reply`, `Event`, or `Error { id, code, reason, issues }` (construct directly from `pactum::Error` via `ServerEnvelope::from_pactum_error`)

Both `ClientEnvelope` and `ServerEnvelope` implement `Normalize`, `Validate`, `ScopedValidate`, and `AsyncValidate`.

## `pactum::contract!` Schema & Codegen Renderers

Declaring `pactum::contract!` generates `Endpoint`, `route_of`, `route_with`, `format_path`, `contract_catalog()`, `contract_operations()`, and (when the `json` feature is enabled):

| Renderer | Output |
|---|---|
| `contract_idl_json()` | Full `ContractCatalog` IR for `cargo pactum diff` and offline tooling |
| `contract_json_schema()` | JSON Schema Draft 2020-12 (`$defs`, `pattern`, numeric/string/array bounds, `anyOf` nullability, `x-pactum-*`) |
| `contract_openapi_json()` | OpenAPI 3.1.0 spec combining passive `operations` routes, schemas, `params`/`query`/`headers`, and `422` validation payloads |
| `contract_agent_tools_json()` | Function/RPC parameter-schema JSON definitions derived from `commands` and `operations` (with top-level `$defs`) |
| `contract_typescript()` | Standalone `.d.ts` declarations for models, discriminated command/event unions, `*Name`/`*ReplyMap`, and `ContractOperations` |
| `contract_typescript_client()` | Thin transport-agnostic typed TypeScript HTTP & WebSocket client backed by `pactum-client` (Rust-only) |

### Custom `Serialize` Overrides (`#[pactum(ts_type)]`)

For manual `Serialize`/`Deserialize` types or `#[serde(with = "...")]` fields whose wire representation differs from the Rust field type, annotate `#[pactum(ts_type = "...")]` on the container or field (include `| null` on nullable `Option<T>` fields when applicable), or pass `TypeScriptOptions::model_overrides` to `pactum::render_typescript_with`.
