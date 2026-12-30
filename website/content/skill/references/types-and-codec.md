# Types, Codecs, Envelopes & Schemas

## Commands, bodies, views, events

All contract types are ordinary annotated Rust structs and enums:

- **WebSocket commands:** an enum with `#[reply(Type)]` on each variant (verified at compile time). Pass `#[export(reply_enum = PeerReply)]` to generate a deduplicated reply enum automatically.
- **Correlated WebSocket envelopes (opt-in):** `pactum::ClientEnvelope<C>` (`{ id, command }`) and `pactum::ServerEnvelope<R, E>` (`Reply`, `Event`, `Error { id, code, reason, issues }`, constructed from `pactum::Error` via `ServerEnvelope::from_pactum_error`).
- **HTTP:** a body struct and a response struct, listed in `pactum::contract! { operations: [ op(Body) -> View @ POST "/path" = 201 ] }`. `@ METHOD "/path" = status` emits a typed `Endpoint` enum (`Endpoint::Op.path()` / `.route()` in Rust, `route_of(Endpoint)` -> `PactumRoute` over BoltFFI) alongside `contract_operations()` and OpenAPI 3.1 paths. Operations also accept optional trailing clauses: `params <ParamsType>`, `query <QueryType>`, `headers <HeadersType>`, and `errors [404, 409, ...]` (`400..=599`).
- **Events:** an enum the host encodes for server pushes.

**Docs & deprecation.** `///` comments on models, fields, enum variants, command variants, and `contract!` operations are captured as `doc` in `ModelSchema` / `FieldSchema` / `VariantSchema` / `CommandSpec` / `OperationSpec` and flow into JSON Schema `description`, OpenAPI `summary` / `description` (operations, path/query/header parameters), Agent Tools `description`, and TypeScript JSDoc (`*/` is escaped as `*\/`). `#[deprecated]` or `#[pactum(deprecated)]` sets `deprecated: true` everywhere (and an `@deprecated` JSDoc tag); `cargo pactum diff` reports newly deprecated items as non-breaking.

**Newtypes, `default` & `flatten`.** A single-field tuple struct (`struct HostId(#[norm(trim)] #[check(hostname)] String);`) derives `Model`, normalizes/validates through its payload, reports issues at the parent field name, and is described as `ModelKind::Newtype` (JSON Schema = the inner schema, TypeScript = `export type HostId = string;`). `#[serde(default)]` makes a field optional in `FieldSchema`, JSON Schema `required`, and TypeScript (`name?: T`). `#[serde(flatten)]` (pair with `#[check(nested)]`) is described with `flatten: true`, rendered as `allOf` in JSON Schema and an intersection (`{ ... } & Inner`) in TypeScript, and reports nested validation issues under flat wire keys; list the flattened inner model in `contract!` `models: [...]` so query/header/body expansion can resolve it; `cargo pactum diff` treats toggling `flatten` as breaking. JSON Schema also understands qualified `std::option::Option`, `Box`/`Arc`/`Rc`, `Vec`/`VecDeque`, `HashSet`/`BTreeSet` (`uniqueItems`), and nested `HashMap`/`BTreeMap` generics.

Serde chooses the on-wire shape (`tag`, `rename_all`, `rename`). For internally tagged enums, put `#[serde(rename_all = "camelCase")]` on **each struct variant** so fields rename; enum-level `rename_all` renames variants only. `FieldIssue.field` and schemas automatically reflect the wire names.

## Encode / decode

```rust
pactum::encode(value, Format::Binary, max_frame_bytes)?;
pactum::decode::<T>(bytes, Format::Json, max_frame_bytes)?;
pactum::decode_with::<T>(bytes, Format::Json, max_frame_bytes, &ctx)?;

// Scoped sync validation & codecs (`Server`, `Client`, or custom ZST):
pactum::validate_model_scoped::<pactum::Client, _>(value)?;
pactum::encode_scoped::<pactum::Client, _>(value, Format::Json, max_frame_bytes)?;
pactum::decode_scoped::<pactum::Server, T>(bytes, Format::Json, max_frame_bytes)?;

// Host-resolved async validation & decode (`Scope = ()` or `Server`/`Client`/custom):
pactum::validate_model_async(value, &resolver).await?;
pactum::validate_model_async_in::<pactum::Server, _, _>(value, &resolver).await?;
pactum::decode_async::<T, _>(bytes, Format::Json, max_frame_bytes, &resolver).await?;
pactum::decode_async_in::<pactum::Server, T, _>(bytes, Format::Json, max_frame_bytes, &resolver).await?;
```

- `Format::Binary`: MessagePack named maps (`rmp_serde::to_vec_named`). Unknown fields ignored; `#[serde(default)]` covers fields older peers omit.
- `Format::Json`: UTF-8 JSON with the same serde attributes (`json` feature). Both `pactum` and `pactum-core` support `--no-default-features --features msgpack` (zero `serde_json`), `--no-default-features --features json` (zero `rmp-serde`), and `--no-default-features` (validation/catalog only).
- `peek_string_field(bytes, format, "id")` / `peek_string_field_bounded(bytes, format, "id", max_frame_bytes)`: streaming pre-decode read of one top-level string without allocating an AST or validating the rest (`peek_string_field` enforces `DEFAULT_PEEK_MAX_BYTES`, 512 KiB).
- `Error::Host { code, reason }` (`Error::host(code, reason)`): distinguishes infrastructure/resolver failures from `Error::Invalid` validation failures (`AsyncValidationError::Host` vs `AsyncValidationError::Issues`).

`#[export]` (or `#[export(max_frame_bytes = 65_536)]`) emits `decode_*`, `encode_*`, `decode_*_with`, `encode_*_with`, plus `*_host` (BoltFFI). Primitive-only structs (such as `OkView { ok: bool }`) require `#[derive(Copy)]` so BoltFFI can pass them directly without heap copies. Adding `scope(...)` / `resolver = ...` also generates `validate/encode/decode_<snake>_<scope>[_async][_with|_host]`. Command enums also emit `*_catalog` and `*_catalog_host`. Applied to a pure `pub fn`, `async fn`, or resolver `trait`, `#[export]` is recommended when targeting BoltFFI, async callback traits, `Error` bridging, or optional `boltffi` / scope feature-gating (direct `#[boltffi::export]` also works alongside `pactum::setup_boltffi!()`; see [business-logic.md](business-logic.md)). Use `pactum::validate_model` / `pactum::validate_model_with` to normalize and validate drafts without byte serialization.

## `pactum::contract!`, IDL, JSON Schema, OpenAPI 3.1 & TypeScript

`pactum::contract!` generates `Endpoint` (when HTTP routes are declared), `route_of`, `contract_catalog()`, `contract_operations()`, plus (when `pactum`'s default `json` feature is enabled) `contract_idl_json()`, `contract_json_schema()` (Draft 2020-12 `$defs` with `pattern` and `x-pactum-*`, including `scope` on `InvariantSpec`, `#[serde(untagged)]`, `#[serde(tag, content)]`, tuple variants, and `x-pactum-rules` / `x-pactum-constraints`), `contract_openapi_json()` (OpenAPI 3.1.0), `contract_agent_tools_json()`, `contract_typescript()` (`.d.ts` discriminated unions with variant JSDoc, `*Name` / `*ReplyMap` helpers, and `ContractOperations` / `ContractEndpointName`, plus `*_host` exports), and `contract_typescript_client()` (thin transport-agnostic typed TypeScript HTTP/WebSocket client backed by `pactum-client` with pluggable `PactumTransport` / `PactumWsTransport`, default `createFetchTransport` / `createWebSocketTransport`, `PactumHttpError` / `PactumWsError`, `CONTRACT_ROUTES`, `ContractRouteName`, traversal-safe path/wildcard interpolation, and correlated WS request/reply + event subscriptions).

For manual `Serialize`/`Deserialize` types whose schema differs from derived field layout, annotate `#[pactum(ts_type = "...")]` on the container or on an individual field (for example, `#[serde(with = "...")]` fields), or pass `TypeScriptOptions::model_overrides` into `pactum::render_typescript_with(&catalog, &opts)`. Field-level `#[pactum(ts_type = "...")]` emits the TypeScript type expression verbatim, so include `| null` on nullable `Option<T>` fields when applicable. Fields with `#[serde(skip_serializing_if = "...")]` automatically emit `optional: true` in `FieldSchema` (pair non-`Option` fields with `#[serde(default)]` if the model is also deserialized from TypeScript/JSON).

Use `cargo pactum idl [-p <crate>]` to emit IDL JSON directly, or pass `-p <crate>` (or an `<idl.json>` path) to `cargo pactum typescript` (`ts`, add `--client [--types-import ./types] [--runtime-import pactum-client]` for the thin transport-agnostic typed HTTP/WS client backed by `pactum-client`) / `cargo pactum schema --format typescript|typescript-client` / `cargo pactum openapi` / `cargo pactum diff [--against <git-ref>] [--refine <type>]...` (`--out <file>` supported on `idl`, `schema`, `typescript`, and `openapi`).
