<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.svg">
  <img alt="wire — Transport-free Rust wire contracts, composable validation &amp; polyglot codecs" src="assets/hero-light.svg" width="880">
</picture>

<br/>
<br/>

[![Views](https://hits.sh/github.com/kevinrodriguez-io/wire.svg?view=today-total&style=flat-square&label=views&color=f97316)](https://hits.sh/github.com/kevinrodriguez-io/wire/)
[![Stars](https://img.shields.io/github/stars/kevinrodriguez-io/wire?style=flat-square&color=eab308)](https://github.com/kevinrodriguez-io/wire/stargazers)
[![Last Commit](https://img.shields.io/github/last-commit/kevinrodriguez-io/wire?style=flat-square&color=38bdf8)](https://github.com/kevinrodriguez-io/wire/commits/main)
[![Rust 1.90+](https://img.shields.io/badge/rust-1.90%2B-ea580c?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![OpenAPI 3.1](https://img.shields.io/badge/OpenAPI-3.1-6ba539?style=flat-square&logo=openapiinitiative&logoColor=white)](https://spec.openapis.org/oas/v3.1.0)
[![License](https://img.shields.io/badge/license-Apache--2.0-22c55e?style=flat-square)](LICENSE)

</div>

**wire** lets you define wire models, normalization pipelines, validation rules, and HTTP/WebSocket contracts **once** in a pure Rust crate with zero IO, then share identical codecs, schemas, and typed route metadata across **Rust, C#, Python, Go, Node.js, Swift, Kotlin, WebAssembly, and OpenAPI 3.1** clients.

- **Rust contract crate (`*-contract`):** Owns data shapes, composable Zod-style rules (`define_rule!`, `#[norm]`, `#[check]`, `#[constraint]`), MessagePack/JSON codecs, typed `Endpoint` descriptors, IDL snapshots, JSON Schema (Draft 2020-12), OpenAPI 3.1, and RPC schema catalogs.
- **Backend host (Rust, C#, Python, Go, Node.js):** Owns web frameworks, WebSocket servers, routing, authentication, and databases.
- **Client apps:** Validate inputs before leaving the device using UniFFI (Swift, Kotlin, browser WASM2) / NAPI-RS, or consume `/openapi.json` directly with zero WASM overhead.

> **Hard boundary:** Contract crates contain **zero** HTTP routers, WebSocket servers, database drivers, async runtimes, `Controller` traits, or `dispatch` macros (enforced by `cargo wire check`).

## Architecture

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/architecture-dark.svg">
  <img alt="wire architecture: Zero-IO Rust contract bridging multi-language server hosts and mobile/web clients" src="assets/architecture-light.svg" width="880">
</picture>

</div>

---

## Quickstart

Add `wire` and `serde` to your contract crate's `Cargo.toml` — `wire` re-exports `WireModel`, `define_rule`, `wire_rule`, `export`, `describe`, `contract`, and all validation/schema primitives under a single dependency:

```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }
wire = { path = "../../crates/wire" } # or published version
```

Define reusable rules, annotated models, commands, and operations in `src/lib.rs`:

```rust
use serde::{Deserialize, Serialize};
use wire::{contract, define_rule, export, WireModel};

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

pub fn no_control_chars(s: &str) -> bool {
    !s.chars().any(char::is_control)
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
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
        string(min = 1, max = 80),
        with(no_control_chars, code = "CONTROL_CHARS", reason = "control characters are not allowed")
    )]
    pub guest_name: String,
    #[norm(trim)]
    #[check(any(email, phone))]
    pub reach_at: String,
    #[check(list(max = 5, unique), each(rule = tag))]
    pub tags: Vec<String>,
    pub start_at_ms: i64,
    pub end_at_ms: i64,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(rename_all = "camelCase")]
pub struct BookingView {
    pub id: i64,
    pub host_handle: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct OkView {
    pub ok: bool,
}

#[export(reply_enum = PeerReply)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(tag = "command", rename_all = "camelCase")]
pub enum PeerCommand {
    #[reply(OkView)]
    #[serde(rename_all = "camelCase")]
    SendPing {
        #[norm(trim)]
        #[check(string(min = 1, max = 64))]
        client_id: String,
    },
}

contract! {
    name: "bookings",
    commands: [PeerCommand],
    operations: [
        create_booking(CreateBookingBody) -> BookingView @ POST "/api/bookings" = 201,
        health() -> OkView @ GET "/health" = 200,
    ],
    events: [BookingCreated],
    models: [CreateBookingBody, BookingView, OkView, PeerReply],
}
```

### Generated Surface

- **Per `#[export]` type:** `encode_<type>`, `decode_<type>`, `encode_<type>_with`, `decode_<type>_with` (plus `*_host` with UniFFI scaffolding and `*_napi` for Node.js). Command enums also generate `<cmd>_catalog()` / `<cmd>_catalog_host()` and an optional deduplicated `reply_enum`.
- **Per `wire::contract!`:** `Endpoint` enum (`Endpoint::CreateBooking.path()`, `.colon_path()`, `.path_with(PathStyle)`, `.format_path(&[...])`, `.route()` returning `RouteMeta`), `route_of(Endpoint)` (`WireRoute`), `route_with(Endpoint, WirePathStyle)`, `format_path(Endpoint, args)`, `route_of_napi`/`route_with_napi`/`format_path_napi`, `contract_catalog()`, `contract_operations()`, `contract_idl_json()`, `contract_json_schema()`, `contract_openapi_json()`, and `contract_agent_tools_json()` (plus `*_host` / `*_napi` wrappers).

---

## Composable Normalization & Validation

Both `encode` and `decode` run the same two-phase pipeline before returning a value or producing bytes:

1. **Normalize (`Normalize`):** Field `#[norm(...)]` -> `rule` normalizers -> collection `each(...)` / `values(...)` normalizers -> `#[check(nested)]` child normalization.
2. **Validate (`Validate`):** Field `#[check(...)]` -> `rule` checks -> collection element/key/value checks -> `nested` child validation -> struct/enum/variant `#[constraint(...)]`.

### Rules, Normalizers & Checks

| Category | Syntax & Examples |
|---|---|
| **Normalizers (`#[norm(...)]`)** | `trim`, `lowercase`, `uppercase`, `strip_whitespace`, `clamp(min = …, max = …)` (any int/float via `ClampNum`), `with = fn_or_closure` (`Fn(&mut T)`), `rule = path` |
| **Strings & text shapes** | `string(min = 1, max = 32, unit = "chars" \| "bytes" \| "utf16")`, `non_empty`, `ascii`, `alphanumeric`, `digits`, `slug`, `charset("a-z0-9_-")`, `starts_with("x")`, `ends_with("y")`, `one_of("a", "b")` |
| **Identifiers, web & phone** | `uuid`, `url`, `https_url`, `email`, `phone`, `phone(locale = "US")`, `phone(locale = self.country_code)` |
| **Numbers & booleans** | `number(min, max, gt, lt, multiple_of)`, `positive`, `non_negative`, `finite` (all signed/unsigned integer and float primitives), `bool(is_true)` |
| **Dates & timestamps** | `date(ymd)` (`CivilDate`), `date(rfc3339)` (strict `Z` or `±HH:MM` offset), `timestamp_ms(after_now, before_now, min, max)` (checked against `ValidationContext`) |
| **Collections & maps** | `list(min, max, unique)`, `each(norm(...), check(...))`, `keys(...)`, `values(...)`, `nested` |
| **Combinators & custom** | `any(email, phone)`, `not(digits)`, `with = fn_path`, `with(\|v: &str\| !v.contains(".."), code = "NO_DOTDOT", reason = "...")`, `rule = path` |
| **Named pipelines** | `define_rule! { pub rule name: Type => [ norm(...), check(...), rule(other) ]; }` or `#[wire_rule(code = "...")]` |
| **Cross-field invariants** | `#[constraint(expr, code = "...", field = "...", reason = "...")]` on structs, enums, or individual enum variants |

> **Pure, synchronous checks only:** Custom `with(...)` predicates and rules are pure CPU functions (e.g. Unicode character checks, checksums, or structural syntax) that run identically across WASM, mobile, and server hosts. Async or stateful checks (database uniqueness, blocklists, permissions) belong in the host after decode.

### Serde Wire-Key Fidelity

`FieldViolation.field`, `ModelSchema`, JSON Schema, and OpenAPI 3.1 emit the actual **wire keys** declared by `#[serde(rename_all = "...")]` and `#[serde(rename = "...")]`.

> **Tip for internally tagged enums:** Serde applies enum-level `rename_all` to variant names only. Add `#[serde(rename_all = "camelCase")]` to individual struct variants as well so their fields serialize in camelCase and match schema/violation keys.

---

## Codecs, Envelopes & Schema Exports

```rust
wire::encode(&value, WireFormat::Binary, max_frame_bytes)?;
wire::decode::<CreateBookingBody>(bytes, WireFormat::Json, max_frame_bytes)?;
wire::decode_with::<CreateBookingBody>(bytes, WireFormat::Json, max_frame_bytes, &ctx)?;
```

- **`WireFormat::Binary`:** MessagePack named maps (`rmp_serde::to_vec_named`). Unknown fields are ignored; pair with `#[serde(default)]` for backwards/forwards schema evolution.
- **`WireFormat::Json`:** UTF-8 JSON (enabled by default via `wire-core`'s `json` feature; `--no-default-features --features msgpack` builds without `serde_json`).
- **Pre-decode inspection:** `peek_string_field(bytes, format, "id")` extracts a top-level string field without validating the full payload.
- **Opt-in WebSocket envelopes:** `ClientEnvelope<C>` (`{ id, command }`) and `ServerEnvelope<R, E>` (`Reply`, `Event`, `Error { id, code, reason, violations }`).
- **Schema & catalog renderers:**
  - `contract_idl_json()` — Full contract IR (`ContractCatalog`) for CI diffs and offline tooling.
  - `contract_json_schema()` — JSON Schema Draft 2020-12 (`$defs`, `pattern`, numeric/string/array bounds, and `x-wire-*` metadata).
  - `contract_openapi_json()` — OpenAPI 3.1.0 spec combining passive `operations` routes, schemas, and structured `422` validation error payloads.
  - `contract_agent_tools_json()` — Function/RPC parameter-schema JSON definitions derived from `commands` and `operations`.

---

## Host Integration & Client Tracks

### Idiomatic Routing with Typed `Endpoint` & Cross-Framework Paths

Passive `@ METHOD "/path/{id}" = status` metadata (also accepting `:id` or trailing `{*rest}` wildcards) is validated at compile time and exported through `Endpoint` + `route_of(Endpoint) -> WireRoute` with zero-verbosity defaults (`path` for `/{id}` & `/{*rest}`, `colon_path` for `/:id` & `/*rest`, `pattern` for Go 1.22+ `METHOD /{id}` & `/{rest...}`), plus `route_with(Endpoint, WirePathStyle)` (`Brace`, `BraceStar`, `BraceDots`, `BracePath`, `ColonStar`, `ColonWildcard`, `Angle`), a `segments` (`Static` | `Param` | `Wildcard`) AST escape hatch, and percent-encoded, traversal-safe `format_path`. OpenAPI 3.1 automatically normalizes `{*rest}` to `{rest}` with `"x-wire-wildcard": true`.

**C# (ASP.NET Core + UniFFI via `uniffi-bindgen-cs`):**

```csharp
var createRoute = KanbanContractMethods.RouteOf(Endpoint.CreateCard);

app.MapPost(createRoute.Path, async (HttpRequest req, BoardDb db, BoardHub hub) =>
{
    using var ms = new MemoryStream();
    await req.Body.CopyToAsync(ms);
    var body = KanbanContractMethods.DecodeCreateCardBodyHost(ms.ToArray(), HostFormat.Json);
    var card = db.CreateCard(body);
    return Results.Bytes(
        KanbanContractMethods.EncodeCardViewHost(card, HostFormat.Json),
        "application/json",
        statusCode: createRoute.Status
    );
});
```

**Python (FastAPI + UniFFI):**

```python
r = contract.route_of(contract.Endpoint.CREATE_USER)

@app.api_route(r.path, methods=[r.method], status_code=r.status)
async def create_user(request: Request):
    body = contract.decode_create_user_body_host(await request.body(), FORMAT)
    ...

# Explicit wildcard style when needed (FastAPI `{filepath:path}` or Flask `<path:filepath>`):
rf = contract.route_with(contract.Endpoint.READ_FILE, contract.WirePathStyle.BRACE_PATH)
```

**Go (`net/http` + UniFFI via `uniffi-bindgen-go`):**

```go
mux := http.NewServeMux()
mux.HandleFunc(contract.RouteOf(contract.EndpointListBookmarks).Pattern, server.List)     // "GET /api/bookmarks"
mux.HandleFunc(contract.RouteOf(contract.EndpointCreateBookmark).Pattern, server.Create) // "POST /api/bookmarks"
// Colon-style frameworks (Gin/Echo) use .ColonPath; Hono/Fastify use WirePathStyle.COLON_WILDCARD
```

**Rust (Axum):**

```rust
let router = Router::new()
    .route(Endpoint::ListContacts.path(), get(list_contacts))
    .route(Endpoint::CreateContact.path(), post(create_contact))
    .route(Endpoint::DeleteContact.path(), delete(delete_contact))
    .route("/openapi.json", get(openapi_spec));

// Struct destructuring works in Rust too:
let RouteMeta { path, colon_path, status, .. } = Endpoint::CreateContact.route();
```

**TypeScript (WASM2 destructuring + traversal-safe URLs) & Kotlin:**

```ts
const { method, colonPath } = routeOf(Endpoint.ListTodos); // colonPath -> "/api/users/:user_id/todos"
const path = formatPath(Endpoint.ListTodos, [userId.toString()]);
const res = await fetch(`${api}${path}`, { method });
```

```kotlin
val (_, method, path, _, status) = routeOf(Endpoint.CREATE_GROUP)
```

**Node.js (`setup_napi!()` — direct JS objects without `JSON.parse`):**

```ts
const catalog = contract.peerCommandCatalog();
const command = contract.decodePeerCommand(payload, "json");
const outBytes = contract.encodePeerServerFrame(frame, "json");
```

### Two Client Consumption Tracks

1. **Shared Rust Codec (UniFFI & WASM2):** Swift, Kotlin, and browser WASM2 apps build native types, validate client-side during `encode_*_host(...)` before sending bytes, decode replies with `decode_*_host(...)`, and catch structured `WireBindError::Invalid { code, reason, violations }` directly without parsing JSON strings.
2. **Zero-WASM OpenAPI 3.1 Consumers:** Frontends or services that do not embed Rust/WASM fetch `/openapi.json` (or run `cargo wire openapi`), resolve routes by `operationId`, and rely on the server's Rust `decode_*` pass for normalization and structured `422` `{ code, reason, violations }` error responses (see [examples/contacts](examples/contacts)).

---

## CLI (`wire-cli`)

`crates/wire-cli` provides contract isolation lints, schema export, and breaking-change detection:

```bash
# Verify *-contract crates pull zero banned IO/DB/runtime crates or handler tokens
cargo run -p wire-cli -- check [-p <crate>]

# Detect breaking vs non-breaking contract changes between two IDL snapshots (exits 1 on breaking changes)
cargo run -p wire-cli -- diff <old.idl.json> <new.idl.json>

# Render JSON Schema (Draft 2020-12) or function-schema JSON from an IDL snapshot
cargo run -p wire-cli -- schema <idl.json> [--format json-schema|agent-tools]

# Render OpenAPI 3.1.0 from an IDL snapshot (with optional route overrides JSON)
cargo run -p wire-cli -- openapi <idl.json> [--routes <routes.json>]
```

---

## Workspace Crates & Examples

### Crates

| Crate | Role |
|---|---|
| `crates/wire` | Single-import facade, `setup_uniffi!`, and `setup_napi!` scaffolding |
| `crates/wire-annotations` | Normalizers, composable checks, `define_rule!` support traits, `CivilDate`, `ValidationContext`, and schemas |
| `crates/wire-annotations-macros` | `#[derive(WireModel)]`, `#[wire_rule]`, `define_rule!` |
| `crates/wire-core` | MessagePack/JSON codec (`msgpack` / `json` features), envelopes, path AST, catalog, IDL, JSON Schema, OpenAPI 3.1 |
| `crates/wire-macros` | `#[export]`, `#[describe]`, and `wire::contract!` |
| `crates/wire-cli` | `cargo-wire` CLI (`check`, `diff`, `schema`, `openapi`) |
| `uniffi-bindgen` | Workspace-pinned UniFFI (`=0.31.2`) CLI binaries (`uniffi-bindgen`, `uniffi-bindgen-swift`, `uniffi-bindgen-go`, `uniffi-bindgen-cs`) |

### Examples

| Example | Transport | Host Stack | Client Stack |
|---|---|---|---|
| [examples/peer-chat](examples/peer-chat) | WebSocket | Node.js (NAPI direct JS objects) + SQLite | Android (Kotlin Compose), iOS (SwiftUI) |
| [examples/todos](examples/todos) | HTTP | Python FastAPI (`Endpoint` + `route_of` + `/openapi.json`) + SQLite | React (WASM2 + TS destructuring) |
| [examples/group-chat](examples/group-chat) | HTTP + WebSocket | Rust Axum (`Endpoint`) + SQLite | React (WASM2), Kotlin, SwiftUI |
| [examples/bookmarks](examples/bookmarks) | HTTP | Go `net/http` (`RouteOf(Endpoint*)`) + SQLite | React (WASM2 + TS destructuring) |
| [examples/contacts](examples/contacts) | HTTP + OpenAPI 3.1 | Rust Axum (`Endpoint` + `/openapi.json`) + SQLite | TypeScript (`zero-WASM` OpenAPI consumer) |
| [examples/kanban](examples/kanban) | HTTP + WebSocket | ASP.NET Core (C# UniFFI `Endpoint`/`RouteOf`) + SQLite | React (WASM2 + WS live notifications) |

---

## Development & Verification

- **Toolchain:** Rust `1.90+` (`rust-version = "1.90"`).
- **Dependency policy:** FFI crates use exact `=` pins (`uniffi = "=0.31.2"`, `uniffi-runtime-wasm = "=0.31.0-8"`, `napi = "=3.16.3"`) so scaffolding matches bindgen; pure-Rust dependencies use standard SemVer ranges.

```bash
# Run workspace unit and doc tests
cargo test --workspace

# Check contract crate isolation
cargo run -p wire-cli -- check

# Regenerate UniFFI (Python, Go, C#, Swift, Kotlin), Node NAPI, and WASM2 React bindings
bash scripts/generate-bindings.sh

# Verify Rust tests, clippy, feature isolation, Python FastAPI tests, and TS typechecks
bash scripts/verify-examples.sh --offline-only

# Full end-to-end verification (also boots live Node, Axum, Go, and OpenAPI consumer integration tests)
bash scripts/verify-examples.sh
```

## License

Apache-2.0
