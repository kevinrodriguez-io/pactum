# Changelog

All notable changes to `pactum` are documented in this file.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.8.0] - 2026-12-29

### Changed (Breaking for FFI Targets)
- **Migrated polyglot FFI backend to BoltFFI `0.33.2`:** Replaced UniFFI (`=0.31.2`), NAPI-RS, `ubrn` (`wasm2`), `uniffi-bindgen`, `uniffi-bindgen-cs`, and `uniffi-bindgen-go` with a single pinned BoltFFI `0.33.2` toolchain covering Swift, Kotlin (direct JNI, no JNA), Java, C#, Python (CPython C-extension wheels), and unified Browser + Node.js WASM (`bundler`, `web`, `nodejs`). See [docs/migrating-to-boltffi.md](docs/migrating-to-boltffi.md) and the `pactum-migrate-boltffi` Agent Skill (`cargo pactum skill --migration`).
  - Replaced `pactum::setup_uniffi!()` and `pactum::setup_napi!()` with `pactum::setup_boltffi!()`, removed `pactum`'s obsolete `serde_json` / `__serde_json` NAPI re-export, and removed the unused pre-BoltFFI `#[derive(PactumExport)]` macro.
  - Primitive-only `#[pactum::export]` structs now derive `Copy` for BoltFFI zero-copy direct struct passing (`cargo pactum add` derives `Copy` automatically on primitive-only models/replies and omits `Eq` when float fields are present).
  - `cargo pactum bindgen` now drives `boltffi` directly (`--lib-out` triggers `boltffi pack android` for Kotlin and copies the compiled cdylib for C#; `--config` supports `boltffi.toml` and sibling `--overlay` files); removed `--lang go`, `--lang napi`, and `TargetConfig::no_format`.
  - Replaced `examples/bookmarks/backend-go` with a zero-dependency Node.js HTTP + SQLite server (`examples/bookmarks/backend-node/server.mjs`) reusing the generated BoltFFI WASM package from `examples/bookmarks/frontend-react`.

### Added
- **Direct in-memory `validate_<model>` / `validate_<model>_host` & zero-alloc borrowed FFI params:** Every `#[pactum::export]` struct and enum now emits `validate_<snake>`, `validate_<snake>_with`, and `validate_<snake>_host` for direct in-memory normalization and validation with zero JSON/MessagePack serialization. Synchronous `#[pactum::export] pub fn` wrappers now preserve borrowed `&str`, `&[u8]`, and primitive `&[T]` parameters directly for BoltFFI zero-alloc borrowing (while keeping owned `String`/`Vec<T>` lowering on `async fn`), accompanied by new **BoltFFI Performance Best Practices** guidance in the docs and `pactum` Agent Skill.
- **Human & Agent BoltFFI migration guides:** Added [docs/migrating-to-boltffi.md](docs/migrating-to-boltffi.md), the dedicated `.agents/skills/pactum-migrate-boltffi/` Agent Skill (`cargo pactum skill --migration` / `cargo pactum skill --all`), and `references/migrating-to-boltffi.md` in the `pactum` skill.
- **Host `@boltffi/runtime` verification in `cargo pactum doctor`:** Discovers host `package.json` files from `out`-only WASM targets (skipping generated `out/package.json`) across all WASM aliases (`wasm`, `ts`, `typescript`, `node`, `nodejs`).

## [0.7.0] - 2026-12-01

### Added
- **Expanded Serde & standard-library model coverage:** `#[derive(Model)]` and `DescribeModel` now support `#[serde(transparent)]` structs, unit structs (`struct Ping;`), `#[serde(skip)]` / `skip_serializing` / `skip_deserializing`, container-level `#[serde(default)]`, enum-level `#[serde(rename_all_fields = "...")]`, asymmetric `#[serde(rename(serialize = "...", deserialize = "..."))]`, `NonZero*` integer types, `IpAddr` / `Ipv4Addr` / `Ipv6Addr`, `Cow<'_, T>`, `Rc<T>` / `Arc<T>`, `VecDeque<T>`, `BTreeSet<T>` / `HashSet<T, S>` / `HashMap<K, V, H>`, tuples, and fixed-size arrays `[T; N]`.
- **Unified `Result` support for synchronous `with` checks (`IntoSyncError`):** Synchronous `#[check(with = ...)]` validators now accept `bool`, `Result<(), E>`, and `Result<bool, E>` across `&'static str`, `String`, `(code, reason)`, `FieldIssue`, and `Vec<FieldIssue>`, matching async checks.
- **Zero-`thiserror` `pactum::setup_uniffi!()` & Node `Buffer`/`Uint8Array` NAPI support:** `setup_uniffi!()` implements `Display` and `std::error::Error` directly on `PactumBindError` so contract crates no longer need `thiserror` in `Cargo.toml`; `setup_napi!()` converts JS `Uint8Array` / `Buffer` inputs and enforces a `128`-level recursion guard against cyclic or deeply nested JS objects.
- **`ClientEnvelope` / `ServerEnvelope` scoped & async validation:** Added `ScopedValidate` and `AsyncValidate` implementations on both WebSocket envelope types.

### Changed
- **Compile-time proc-macro diagnostics:** `#[norm]`, `#[check]`, `#[constraint]`, `#[export]`, and `contract!` now reject unknown argument keys, inverted numeric/length/timestamp bounds (`min > max`, `gt >= lt`), `multiple_of = 0`, negative `usize` bounds, misplaced container `#[check]` attributes, partial `#[reply(...)]` enum coverage, and invalid HTTP methods/status codes at compile time instead of silently ignoring them.
- **Exact `serde` case conversion & raw-identifier stripping:** Replaced heuristic `heck` case conversion in `pactum-syntax` with exact `serde_derive` `RenameRule` rules plus `IdentExt::unraw()` handling for `r#type` fields/variants.
- **Stricter codec, validator, & CLI gates:**
  - `Format::Binary` (MessagePack) enforces a `128`-level depth limit and rejects trailing bytes after the root value; `encode*` bounds memory allocation via `LimitedWriter` before materializing oversized frames; `peek_string_field` rejects duplicate target keys.
  - `f32` numeric bounds and `clamp` evaluate in `f32` precision without `f64` widening drift; float `multiple_of` uses exact IEEE-754 remainder (`%`) and exact `i128` checks above $2^{53}$; `LengthUnit` bounds iteration to $O(\text{max})$; `trim`/`lowercase`/`uppercase` mutate `String` buffers in place without reallocating on ASCII inputs.
  - Hardened `url` / `https_url`, `email`, `phone` (rejecting `+0...` country codes and widening `DE` dial plan to `3..=12`), and route path templates (rejecting digit-leading param names, `.`/`..` static segments, and metacharacters).
  - JSON Schema / OpenAPI 3.1 emit `anyOf: [T, { "type": "null" }]` for `Option<T>` object/variant fields, omit response `content` on `204`/`205` unit responses, and attach top-level `$defs` in `render_agent_tools_json()` when `$ref` is used.
  - `cargo pactum diff` now flags HTTP status changes, `#[constraint]` changes, collection item/map subschema tightening, newly added bounds/formats, and `--refine` container-wrapping mismatches; `cargo pactum check` catches aliased `std` IO imports, `std::os::*` handle/socket modules, `include*!` file macros, `build.rs`, and `[lib] path` sources.
  - `pactum-client` (`http.ts` / `ws.ts`): `createFetchTransport` throws `PactumHttpError` on unexpected empty/`204`/non-JSON bodies when `expectsBody` is true; `createWebSocketTransport` removes aborted/timed-out queued frames before socket open and drains pending `Blob` decodes before firing `close`.

### Fixed
- **Scoped checks inside combinators & collections:** `ScopedValidate` now propagates `server(...)` / `client(...)` / `scope(...)` checks inside `each(...)`, `keys(...)`, `values(...)`, `any(...)`, and `not(...)`.
- **Nested collection `FieldIssue.field` paths:** Nested indexed collections now format paths as `matrix[0][1]` and `groups.alpha[0]` instead of `matrix[0].[1]`.
- **TypeScript reserved property & promise-hazard identifiers:** Quoted `["__proto__"]` keys in `render_typescript` and guarded `.then` method bindings in `render_typescript_client` so HTTP/WS clients are never treated as JS `Thenable`s when awaited.
- **`cargo pactum diff --against` safety:** Hardened git ref validation (`--end-of-options`), guaranteed temporary worktree cleanup on early failure, and pruned stale worktree metadata before extraction.

## [0.6.1] - 2026-12-01

### Changed
- **Unscoped `pactum-client` npm package:** Renamed the TypeScript runtime package (`packages/pactum-client`) and default generated client import (`DEFAULT_TS_RUNTIME_IMPORT`) from `@pactum/client` to unscoped `pactum-client`.

## [0.6.0] - 2026-12-01

### Added
- **Transport-agnostic typed TypeScript HTTP & WebSocket client codegen + `@pactum/client` runtime package:** Added the standalone zero-dependency TypeScript runtime package [`packages/pactum-client`](packages/pactum-client) (`@pactum/client`, Apache-2.0), plus thin codegen via `render_typescript_client` / `render_typescript_client_with` (`TypeScriptClientOptions` with `types_import` and `runtime_import`), `contract_typescript_client()` from `pactum::contract!`, `cargo pactum ts --client [--types-import <path>] [--runtime-import <specifier>]`, and `cargo pactum schema --format typescript-client`. Strict TypeScript (`--strict --exactOptionalPropertyTypes --verbatimModuleSyntax`) covering:
  - **HTTP operations:** pluggable `PactumTransport<RequestOptions, Operation>` (for `axios`, `ky`, `ofetch`, or custom transports), default `createFetchTransport` adapter (`HeadersInit`, full `RequestInit` / `credentials`, `PactumHttpError`), `CONTRACT_ROUTES`, `ContractRouteName`, traversal-safe path/wildcard interpolation, `ContractClient<RequestOptions>`, and declarative `bindHttpClient` / `createClient`.
  - **WebSocket commands & events:** `PactumClientEnvelope<C>`, `PactumServerEnvelope<R, E>`, `PactumWsError`, pluggable `PactumWsTransport<SendOptions>` (for browser `WebSocket`, Node `ws`, reconnect wrappers, or custom codecs/transports), default `createWebSocketTransport` (with connect-time queuing, FIFO async `Blob`/binary decoding, and custom `encode`/`decode` hooks), `PactumWsBaseClient<TEvent>`, `ContractWsClient<SendOptions>`, and declarative `bindWsClient` / `createWsClient` with correlated replies, `timeoutMs`, `AbortSignal`, and `onEvent`/`onError`/`onClose` subscriptions.
- **TypeScript enum & command variant JSDoc:** `render_typescript` now emits `/** ... */` JSDoc and `@deprecated` tags directly on enum and command union variants.
- **Contacts `@pactum/client` reference example & cross-OS hygiene:** Added [`examples/contacts/client-ts`](examples/contacts/client-ts) demonstrating generated `@pactum/client` usage against `contacts-axum`, `scripts/verify-ts-client.sh`, and root `.gitattributes` (`eol=lf`).
- **Cross-OS CI & automated releases:** Added `typescript-client`, `macos-latest`, and `windows-latest` jobs to `.github/workflows/ci.yml` and a tag-driven `.github/workflows/release.yml` workflow verifying both Cargo and `@pactum/client` versions.

### Changed
- **Stricter CLI validation:** `cargo pactum init --targets ...` now validates targets (supporting all language aliases) and slug before creating directories, and `cargo pactum add` rejects operation-only flags (`--method`, `--path`, `--body`, `--response`, `--status`, `--params`, `--query`, `--headers`, `--errors`) on non-operation kinds.
- **`#[export]` command enum serde fidelity:** Non-`Model` fallback catalog generation in `expand_enum` now honors `#[serde(rename_all)]`, `#[serde(rename)]`, `#[serde(default)]`, `#[serde(skip_serializing_if)]`, `#[serde(flatten)]`, and `Option<T>` optionality.

### Fixed
- **Built-in `pactum::FieldIssue` in TypeScript codegen:** Contracts whose models or operations reference `pactum::FieldIssue` now automatically emit `export type FieldIssue` in `.d.ts` and client output (without clobbering custom `FieldIssue` models).

### Removed
- Removed `ServerEnvelope::from_wire_error` (deprecated since `0.4.0` in favor of `ServerEnvelope::from_pactum_error`).

## [0.5.0] - 2026-11-30

### Added
- **Docs & deprecation propagation:** `///` comments and `#[deprecated]` / `#[pactum(deprecated)]` on models, fields, enum variants, command variants, and `contract!` operations are captured in `ModelSchema` / `FieldSchema` / `VariantSchema` / `CommandSpec` / `OperationSpec` (`doc`, `deprecated`) and rendered as JSON Schema `description` / `deprecated`, OpenAPI `summary` / `description` / `deprecated` (operations and parameters), Agent Tools metadata, and TypeScript JSDoc (`@deprecated`, `*/` escaped). `cargo pactum diff` reports newly deprecated items as non-breaking.
- **Newtype structs:** single-field tuple structs derive `Model` (`ModelKind::Newtype`), validate/normalize their payload, report issues at the parent field, and render as inner schema / TypeScript type aliases.
- **`#[serde(default)]` and `#[serde(flatten)]` support:** defaulted fields are optional in IDL/JSON Schema/TypeScript; flattened fields use `allOf` in JSON Schema, TypeScript intersections, and flat validation issue keys. `cargo pactum diff` flags `flatten` changes as breaking and newtype inner-type changes via the usual type rules.
- **New zero-dependency validators:** `ipv4`, `ipv6`, `ip`, `hostname` (RFC 1123), `semver` (strict 2.0.0), and `hex` (`check_ipv4`, `check_ipv6`, `check_ip`, `check_hostname`, `check_semver`, `check_hex`) with JSON Schema `format` / `pattern` mapping, unit tests, and property tests.
- **Qualified collection types in JSON Schema:** `std::option::Option`, `Box` / `Arc` / `Rc`, `VecDeque`, `HashSet` / `BTreeSet` / `IndexSet` (`uniqueItems`), and nested-generic maps (`HashMap` / `BTreeMap` / `IndexMap` with top-level comma splitting).
- **CLI:** `cargo pactum add operation` accepts `--params`, `--query`, `--headers`, and `--errors 404,409` (validated `400..=599`); `cargo pactum init --targets ...` generates a matching `pactum.toml`.
- **UniFFI parity:** `PactumOperationSpec` now exposes `path_params`, `query`, `headers`, `errors`, `doc`, and `deprecated`; `PactumFieldSchema` exposes `doc`, `deprecated`, and `flatten`; `PactumCommandSpec` exposes `doc` and `deprecated`. Example bindings were regenerated.
- **Richer HTTP operations in `contract!`:** Optional `params <Type>`, `query <Type>`, `headers <Type>`, and `errors [404, 409, ...]` clauses on operations, propagated into `OperationSpec`, `contract_catalog().models`, OpenAPI 3.1 (`parameters`, `422` + declared error responses), Agent Tools schemas, TypeScript `ContractOperations`, and `cargo pactum diff`.
- **`cargo pactum idl` & live crate rendering:** New `cargo pactum idl [-p <crate>] [--features <csv>] [--out <file>]` extracts `ContractCatalog` JSON directly from any contract crate; `schema`, `typescript`/`ts`, and `openapi` accept `-p`/`--dir` directly without requiring a pre-saved `<idl.json>` file.
- **`cargo pactum diff --against <git-ref>`:** Diffs tracked `<idl.json>` against `git show <ref>:<path>` or extracts and compares live catalogs via temporary detached worktree.
- **Declarative `pactum.toml`:** `[[target]]` configuration drives `cargo pactum bindgen --all [--only <csv>]`, supports `--lib-out` and `--no-format`, parses custom `ts:` paths from `ubrn.config.yaml` for `wasm-opt`, and supports `[check]` allow/ban overrides (`allow_io_crates`, `extra_banned_io_crates`, `crates`).
- **CI, docs & diagnostics:** Added `.github/workflows/ci.yml` (Clippy, workspace/feature-isolation/doctest suites, MSRV `1.90.0`, WASM release size budget, packaging dry-run), property tests (`proptest`), proc-macro diagnostic tests, `scaffold_compiles` integration test, runnable rustdoc examples, `CONTRIBUTING.md`, and `SECURITY.md`.

### Changed
- **Workspace hygiene:** Unified crate versions and lints via `[workspace.package]` / `[workspace.lints]`; decoupled `uniffi-bindgen` into a standalone excluded workspace.
- **Macro internals & CLI tooling:** Modularized `pactum-syntax::model` and `pactum-macros::export` with shared `pactum_syntax::scope`; migrated `cargo-pactum` to `clap` (derive), `toml_edit`, `glob` workspace discovery (honoring `exclude`), and AST-based `syn::visit::Visit` purity checks.

### Deprecated
- Marked `ServerEnvelope::from_wire_error` as `#[deprecated(since = "0.4.0")]` in favor of `ServerEnvelope::from_pactum_error`.

### Fixed
- Eliminated non-ASCII UTF-8 slicing panic and signed-number `+` acceptance in `check_rfc3339` / `check_ymd`.
- Rejected multi-`@` / whitespace / bad label edge cases in `check_email` and integer precision loss / `NaN` bypasses across numeric/NAPI bounds.
- Bounded `peek_string_field` via `DEFAULT_PEEK_MAX_BYTES` (`peek_string_field_bounded`) and fixed `json` / `msgpack` feature isolation so `msgpack`-only builds never pull `serde_json`.

## [0.4.0] - Initial crates.io release

- Initial workspace release of `pactum`, `pactum-core`, `pactum-annotations`, `pactum-annotations-macros`, `pactum-macros`, `pactum-syntax`, and `cargo-pactum`.
