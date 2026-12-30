<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.svg">
  <img alt="pactum: Transport-free Rust contracts, shared business logic &amp; polyglot codecs" src="assets/hero-light.svg" width="880">
</picture>

<br/>
<br/>

[![Crates.io](https://img.shields.io/crates/v/pactum?style=flat-square&color=ea580c)](https://crates.io/crates/pactum)
[![Stars](https://img.shields.io/github/stars/kevinrodriguez-io/pactum?style=flat-square&color=eab308)](https://github.com/kevinrodriguez-io/pactum/stargazers)
[![Last Commit](https://img.shields.io/github/last-commit/kevinrodriguez-io/pactum?style=flat-square&color=38bdf8)](https://github.com/kevinrodriguez-io/pactum/commits/main)
[![Rust 1.90+](https://img.shields.io/badge/rust-1.90%2B-ea580c?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![OpenAPI 3.1](https://img.shields.io/badge/OpenAPI-3.1-6ba539?style=flat-square&logo=openapiinitiative&logoColor=white)](https://spec.openapis.org/oas/v3.1.0)
[![License](https://img.shields.io/badge/license-Apache--2.0-22c55e?style=flat-square)](LICENSE)

</div>

**pactum** lets you define wire models, normalization pipelines, validation rules, HTTP/WebSocket contracts, and **any shared pure business logic** **once** in a pure Rust crate with zero IO, then share identical codecs, schemas, typed route metadata, and domain logic across **Rust, C#, Python, Java, Node.js, Swift, Kotlin, WebAssembly, and OpenAPI 3.1** surfaces via **[BoltFFI](https://github.com/boltffi/boltffi)** so calculations, rules, and behavior stay consistent everywhere.

- **Rust contract & logic crates (`*-contract`, `*-logic`):** Own data shapes, composable Zod-style rules (`define_rule!`, `#[norm]`, `#[check]`, `#[constraint]`), shared pure business logic (`#[pactum::export] pub fn` or direct `#[boltffi::export]` for pricing/scoring calculations, state machines, permission checks, derived state, parsers, and `pactum::validate_model`), MessagePack/JSON codecs, typed `Endpoint` descriptors, IDL snapshots, JSON Schema (Draft 2020-12), OpenAPI 3.1, and RPC schema catalogs.
- **Backend host (Rust, C#, Python, Java, Node.js):** Owns web frameworks, WebSocket servers, routing, authentication, and databases, while running the exact same Rust contracts and business logic.
- **Client apps:** Compute quotes/scores, query valid transitions and derived UI state, validate drafts before leaving the device, and encode/decode payloads via BoltFFI (Swift, Kotlin, Java, browser & Node.js WASM), or consume `/openapi.json` / `pactum-client` directly with zero WASM overhead.

> **Hard boundary:** Contract and logic crates (`*-contract`, `*-logic`) contain **zero** HTTP routers, WebSocket servers, database drivers, async runtimes, `std::{fs,net,process,env}` or `std::os::*` IO calls, compile-time `include*!` file embeds, `trait Controller`, `fn dispatch`, or `fn/mod ws_channel` definitions (enforced by `cargo pactum check` across default + optional feature dependency trees and `syn` AST inspection).

> **Upgrading from UniFFI / NAPI-RS / `ubrn` / Go?** Follow the [BoltFFI Migration Guide](docs/migrating-to-boltffi.md) or install the dedicated migration skill (`npx skills add kevinrodriguez-io/pactum --skill pactum-migrate-boltffi` or `cargo pactum skill --migration`).

## Architecture

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/architecture-dark.svg">
  <img alt="pactum architecture: Zero-IO Rust contracts and shared business logic bridging server hosts and Swift, Kotlin, BoltFFI WASM, and OpenAPI 3.1 clients" src="assets/architecture-light.svg" width="880">
</picture>

</div>

---

## Setup & Installation

### 1. Prerequisites by Target

| Target | Required Tooling | Notes |
|---|---|---|
| **Core (Rust)** | [Rust `1.90+` & `cargo`](https://rustup.rs) | Required for all contract & logic crates |
| **CLI (`cargo-pactum`)** | `cargo install cargo-pactum` | Installs `cargo pactum` / `pactum` (`init`, `add`, `bindgen`, `check`, `doctor`, `dev`, `idl`, `diff`, `schema`, `ts`, `openapi`) |
| **BoltFFI Bindgen CLI** | `cargo install boltffi_cli --version 0.33.2` (or prebuilt binary from [boltffi releases](https://github.com/boltffi/boltffi/releases/tag/v0.33.2)) | Single pinned generator for Swift, Kotlin, Java, C#, Python, and WASM/TypeScript (`boltffi = "=0.33.2"`) |
| **Browser / React & Node.js (`WASM`)** | `rustup target add wasm32-unknown-unknown`, Node.js `18+`, optional `wasm-opt` | One BoltFFI WASM/TypeScript package (`bundler`, `web`, `nodejs` targets) powers both browser frontends and Node.js backends; `package.json` needs `@boltffi/runtime@0.33.2`, `typescript`, and `@types/node` |
| **Python (`BoltFFI`)** | Python `3.10+` with `pip` | `boltffi pack python` builds a native CPython C-extension wheel (no `ctypes` overhead) |
| **Swift / Kotlin / Java / C# (`BoltFFI`)** | Target SDK (`Xcode`, `Android NDK`, `JDK`, or `.NET 8+`) | Direct C ABI / JNI / P/Invoke bindings via `cargo pactum bindgen --lang <swift\|kotlin\|java\|cs>` |
| **TypeScript Client (`pactum-client`)** | `npm install pactum-client` (Node `20+` or browser `fetch` / `WebSocket`) | Zero-WASM typed HTTP & WS client via `cargo pactum ts --client` |
| **OpenAPI 3.1 (zero-WASM)** | None | Serve `contract_openapi_json()` or run `cargo pactum openapi` |

---

### 2. Setup for Coding Agents

Install the `pactum` Agent Skill so Claude Code, Cursor, Codex, Antigravity, and Gemini CLI follow contract boundaries, wire-key rules, and polyglot bindgen workflows automatically:

```bash
# Install into the current repository (`.agents/skills/pactum/`)
npx skills add kevinrodriguez-io/pactum

# Or install globally across all projects
npx skills add kevinrodriguez-io/pactum -g
```

Without Node/`npx`, install the exact same embedded skill offline via the CLI:

```bash
cargo pactum skill            # writes `.agents/skills/pactum/` (add `--claude` for `.claude/skills` symlink)
cargo pactum skill --global   # writes `~/.agents/skills/pactum/`
```

*(Note: `cargo pactum init` also installs `.agents/skills/pactum/` automatically unless `--no-skill` is passed.)*

---

### 3. Setup via CLI (`cargo pactum`)

Install the CLI once (exposes both `cargo pactum <cmd>` and standalone `pactum <cmd>`):

```bash
cargo binstall cargo-pactum   # prebuilt binary (fast)
# or compile from source:
cargo install cargo-pactum
```

#### Option A: New project or existing non-Rust repo (Python, Node, .NET, Java, React, iOS, Android)

```bash
cargo pactum init my-app --with-logic --targets wasm
```

This creates a clean zero-IO workspace alongside your existing backend/clients:

```text
my-app/
├── Cargo.toml                 # Workspace + [profile.release] + [profile.wasm]
├── pactum.toml                # Added when `--targets` is non-empty
├── .agents/skills/pactum/     # Embedded agent skill (omit with `--no-skill`)
├── logic/                     # Pure FFI-free `my-app-logic` crate (`--with-logic`)
└── contract/                  # `my-app-contract` (`cdylib` + `staticlib` + `rlib`, feature-gated `boltffi`)
    ├── Cargo.toml
    ├── src/{lib.rs, logic.rs}
    └── tests/roundtrip.rs
```

Whenever `--targets` is non-empty (`python`, `swift`, `kotlin`, `java`, `cs`, `wasm` / `node`), `init` writes a ready-to-run `pactum.toml` with one `[[target]]` per requested target so `cargo pactum bindgen --all` works immediately. One BoltFFI WASM package covers both browser frontends (`bundler.js` / `web.js`) and Node.js backends (`node.js`), so no separate native Node addon crate is needed.

#### Option B: Existing Rust workspace or single-crate repo

Run inside your repository root:

```bash
cargo pactum init billing --with-logic
```

- **Existing `[workspace]`:** Creates `crates/billing-contract` (and `crates/billing-logic`) and inserts only the new paths into `[workspace].members` without touching existing crates.
- **Single-package `[package]`:** Creates `crates/billing-contract` and appends `[workspace]`. Add `billing-contract = { path = "crates/billing-contract" }` to your server crate's `[dependencies]` (e.g. Axum, Actix).

#### Option C: Existing shared Rust core (`rust-domain` / custom FFI)

If you already share a zero-IO Rust crate across mobile or Node.js (such as a [`kevinrodriguez-io/rust-domain`](https://github.com/kevinrodriguez-io/rust-domain) `core/` workspace, hand-rolled FFI, `wasm-bindgen`, or a `serde` DTO crate), you can standardize incrementally:

- **Wrap or adopt in-place:** Keep `core/` pure and add a `*-contract` crate in front of it, or add `pactum` directly inside `core/`.
- **Standardize validation & unify JS/TS:** Replace ad-hoc field validation with `define_rule!` + `Model` (`FieldIssue` errors, OpenAPI 3.1, `cargo pactum diff`) and replace separate Node native addons with a single BoltFFI WASM/TypeScript package.
- **Enforce purity on existing crates:** Lint any crate name with `cargo pactum check -p <your-core-crate>`.

See [docs/existing-rust-cores.md](docs/existing-rust-cores.md) for the step-by-step migration guide and before/after examples.

#### Day-to-day workflow: add items, check boundaries, generate bindings

```bash
# Scaffold rules, models, HTTP operations, WS commands, and pure logic
cargo pactum add rule handle
cargo pactum add model BookingView --fields "id:i64,hostHandle:String"
cargo pactum add operation create_booking --method POST --path "/api/bookings" --body CreateBookingBody --response BookingView --status 201
cargo pactum add operation get_booking --method GET --path "/api/bookings/{id}" --response BookingView --params BookingParams --query BookingQuery --headers BookingHeaders --errors 404,409
cargo pactum add command SendPing --reply OkView
cargo pactum add logic quote_booking_cents
cargo pactum add logic validate_booking_draft

# Run round-trip tests and enforce zero-IO contract boundaries
cargo test --workspace
cargo pactum check

# Generate bindings for any target (use `--features server` / `--features client` to split scoped contracts)
cargo pactum bindgen --lang python --features server --out backend/generated
cargo pactum bindgen --lang kotlin --features client --out android/app/src/main/java
cargo pactum bindgen --lang swift  --features client --out ios/App/Generated
cargo pactum bindgen --lang java   --features server --out backend/java/generated
cargo pactum bindgen --lang cs     --features server --out backend/Generated
cargo pactum bindgen --lang wasm   --features client --out frontend/src/generated --release
cargo pactum bindgen --lang wasm   --features server --out backend-node/generated --release
```

---

### 4. Manual Crate Setup (`Cargo.toml` + `src/lib.rs`)

Choose the `Cargo.toml` shape that matches your targets:

**Pure-Rust / Axum / OpenAPI 3.1 contract crate:**

```toml
[package]
name = "bookings-contract"
version = "0.1.0"
edition = "2021"
rust-version = "1.90"

[dependencies]
pactum = "0.8"
serde = { version = "1.0", features = ["derive"] }
```

**Polyglot BoltFFI (Swift, Kotlin, Java, C#, Python, Browser & Node.js WASM) contract crate** (adds feature-gated BoltFFI so pure-Rust tests stay FFI-free):

```toml
[package]
name = "bookings-contract"
version = "0.1.0"
edition = "2021"
rust-version = "1.90"

[lib]
crate-type = ["cdylib", "staticlib", "rlib"]

[features]
default = []
boltffi = ["dep:boltffi"]
server = [] # Optional compile-time scope gate (`--features server`)
client = [] # Optional compile-time scope gate (`--features client`)

[dependencies]
async-trait = "0.1" # Only required if exporting async callback traits
boltffi = { version = "=0.33.2", optional = true }
pactum = "0.8"
serde = { version = "1.0", features = ["derive"] }
```

Define reusable rules, annotated models, commands, events, and operations in `src/lib.rs`:

```rust
use serde::{Deserialize, Serialize};
use pactum::{contract, define_rule, export, Model};

#[cfg(feature = "boltffi")]
pactum::setup_boltffi!();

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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct BookingView {
    pub id: i64,
    pub host_handle: String,
}

#[export]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct OkView {
    pub ok: bool,
}

#[export(reply_enum = PeerReply)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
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

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum BookingEvent {
    #[serde(rename_all = "camelCase")]
    BookingCreated { id: i64 },
}

contract! {
    name: "bookings",
    commands: [PeerCommand],
    operations: [
        create_booking(CreateBookingBody) -> BookingView @ POST "/api/bookings" = 201,
        health() -> OkView @ GET "/health" = 200,
    ],
    events: [BookingEvent],
    models: [CreateBookingBody, BookingView, OkView, PeerReply, BookingEvent],
}
```

### Generated Surface

- **Per `#[export]` struct/enum:** `validate_<type>`, `validate_<type>_with`, `encode_<type>`, `decode_<type>`, `encode_<type>_with`, `decode_<type>_with`, plus `*_host` (BoltFFI). Use `validate_<type>_host` for direct in-memory normalization/validation without JSON/MessagePack serialization, and reserve `encode_*_host` / `decode_*_host` for IO edges (HTTP/WebSocket/disk). Primitive-only structs (`Copy` types such as `OkView`) automatically use BoltFFI's zero-copy direct struct passing (`#[derive(Copy)]`). When `scope(...)` / `resolver = ...` is configured, also emits scoped sync/async helpers (`validate_<type>_<scope>`, `encode_<type>_<scope>`, `decode_<type>_<scope>`, `validate_<type>_<scope>_async`, `decode_<type>_<scope>_async`, plus `*_host`). Command enums also generate `<cmd>_catalog()` / `<cmd>_catalog_host()` and an optional deduplicated `reply_enum`.
- **Per `#[export]` pure/async function or resolver trait:**
  - Synchronous `#[export] pub fn` preserves borrowed `&str`, `&[u8]`, and primitive `&[T]` directly in BoltFFI wrappers for zero-alloc FFI crossing while lowering owned `String`/`Vec<T>` only where required (e.g. `async fn`), exporting idiomatic bindings for Swift, Kotlin, Java, C#, Python, and WASM/TypeScript (browser & Node.js).
  - `#[export] pub trait` + `#[export] pub async fn(..., r: &dyn Resolver)` lets contract crates declare host-resolved async interfaces (DB uniqueness, permission/policy lookups) with zero IO or Tokio dependencies inside the contract crate, generating BoltFFI callback traits and async host adapters.
- **Per `pactum::contract!`:** `Endpoint` enum (`Endpoint::CreateBooking.path()`, `.colon_path()`, `.path_with(PathStyle)`, `.format_path(&[...])`, `.route()` returning `RouteMeta`), `route_of(Endpoint)` (`PactumRoute`), `route_with(Endpoint, PactumPathStyle)`, `format_path(Endpoint, args)`, `contract_catalog()`, `contract_operations()`, `contract_idl_json()`, `contract_json_schema()`, `contract_openapi_json()`, `contract_agent_tools_json()`, `contract_typescript()`, and `contract_typescript_client()` (plus `*_host` wrappers for BoltFFI). Operations also accept optional `params <Type>`, `query <Type>`, `headers <Type>`, and `errors [404, 409]` clauses after `@ METHOD "/path" = status` to emit typed OpenAPI/Agent-Tools parameters, error responses, TypeScript `ContractOperations` metadata, and typed client methods.

---

## Composable Normalization & Validation

Both `encode` and `decode` run the same two-phase pipeline before returning a value or producing bytes:

1. **Normalize (`Normalize`):** Field `#[norm(...)]` -> `rule` normalizers -> collection `each(...)` / `values(...)` normalizers -> `#[check(nested)]` child normalization.
2. **Validate (`Validate`):** Field `#[check(...)]` -> `rule` checks -> collection element/key/value checks -> `nested` child validation -> struct/enum/variant `#[constraint(...)]`.

> **Strict separation:** Validators (`email`, `phone`, `date(rfc3339)`, etc.) do not implicitly trim whitespace. Pair them with `#[norm(trim)]` (or `norm(trim)` in `define_rule!`) whenever leading/trailing whitespace should be stripped before validation.

### Docs, Deprecation, Newtypes, `transparent`, `default` & `flatten`

- **Rust docs become contract docs:** `///` comments on models, fields, enum variants, command variants, and `contract!` operations flow into `contract_catalog()` / IDL (`doc`), JSON Schema `description`, OpenAPI `summary` / `description` / parameter descriptions, Agent Tools `description`, and TypeScript JSDoc (`*/` is escaped). Operations take docs as leading `///` comments inside `operations: [ ... ]`.
- **Deprecation:** `#[deprecated]` or `#[pactum(deprecated)]` on models, fields, variants, commands, and operations emits `deprecated: true` in JSON Schema / OpenAPI / Agent Tools and an `@deprecated` JSDoc tag. `cargo pactum diff` reports newly deprecated items as non-breaking.
- **Newtypes, `#[serde(transparent)]` & unit structs:** single-field tuple structs (`struct HostId(#[norm(trim)] #[check(hostname)] String);`) and single-active-field `#[serde(transparent)]` named structs derive `Model`, normalize/validate their inner payload, report issues at the parent field (`host`, `replicas[1]`), render as the inner JSON Schema type, and export as TypeScript type aliases (`kind: "newtype"`). Unit structs (`struct Ping;`) also derive `Model`.
- **`#[serde(default)]`, `#[serde(flatten)]`, `#[serde(skip)]` & `rename_all_fields`:** field- or container-level `#[serde(default)]` marks fields optional in the IDL, JSON Schema `required`, and TypeScript (`retries?: number`). `#[serde(skip)]` (plus `skip_serializing` / `skip_deserializing`), `#[serde(rename_all_fields = "...")]` on enums, and `#[serde(rename(serialize = "...", deserialize = "..."))]` follow exact `serde` wire semantics. Flattened fields merge into the parent (`allOf` in JSON Schema, `{ ... } & Inner` in TypeScript) with flat validation issue keys; list flattened inner models in `contract!`'s `models: [...]` so OpenAPI/Agent Tools can expand them.
- **Standard-library types out of the box:** `NonZero*` integers, `IpAddr` / `Ipv4Addr` / `Ipv6Addr`, `Cow<'_, T>`, `Box` / `Rc` / `Arc`, `VecDeque`, `HashSet` / `BTreeSet`, `HashMap` / `BTreeMap` (including custom hashers), tuples, and fixed-size arrays `[T; N]` implement `Normalize`, `Validate`, `ScopedValidate`, and `AsyncValidate` with matching JSON Schema / TypeScript mappings.

### Rules, Normalizers & Checks

| Category | Syntax & Examples |
|---|---|
| **Normalizers (`#[norm(...)]`)** | `trim`, `lowercase`, `uppercase`, `strip_whitespace`, `clamp(min = …, max = …)` (any int/float via `ClampNum`), `with = fn_or_closure` (`Fn(&mut T)`), `rule = path` |
| **Strings & text shapes** | `string(min = 1, max = 32, unit = "chars" \| "bytes" \| "utf16")`, `non_empty`, `ascii`, `alphanumeric`, `digits`, `slug`, `charset("a-z0-9_-")`, `starts_with("x")`, `ends_with("y")`, `one_of("a", "b")` |
| **Identifiers, web & phone** | `uuid`, `url`, `https_url`, `email`, `phone`, `phone(locale = "US")`, `phone(locale = self.country_code)` |
| **Network, versions & encodings** | `ipv4`, `ipv6`, `ip`, `hostname` (RFC 1123), `semver` (strict SemVer 2.0.0), `hex` (zero-dependency, IO-free checks that map to JSON Schema / OpenAPI `format` or `pattern`) |
| **Numbers & booleans** | `number(min, max, gt, lt, multiple_of)`, `positive`, `non_negative`, `finite` (all signed/unsigned integer and float primitives), `bool(is_true)` |
| **Dates & timestamps** | `date(ymd)` (`CivilDate`), `date(rfc3339)` (strict `Z` or `±HH:MM` offset), `timestamp_ms(after_now, before_now, min, max)` (checked against `ValidationContext`) |
| **Collections & maps** | `list(min, max, unique)`, `each(norm(...), check(...))`, `keys(...)`, `values(...)`, `nested` |
| **Combinators & custom** | `any(email, phone)`, `not(digits)`, `with = fn_path` (`bool`, `Result<(), E>`, or `Result<bool, E>` via `IntoSyncError`), `with(\|v: &str\| !v.contains(".."), code = "NO_DOTDOT", reason = "...")`, `rule = path` |
| **Named pipelines** | `define_rule! { pub rule name: Type => [ norm(...), check(...), rule(other) ]; }` or `#[pactum_rule(code = "...")]` |
| **Cross-field invariants** | `#[constraint(expr, code = "...", field = "...", reason = "...")]`, `#[constraint(async_with(fn_path), ...)]`, `#[constraint(resolve(method \| scope::method), ...)]` on structs, enums, or variants |
| **Scopes & async checks** | `server(...)`, `client(...)`, `scope(name, ...)`, `resolve(method \| scope::method, code = "...", reason = "...", always = true)`, `async_with(fn_path)`, `async_rule(path)`, `async_nested` |

---

## Host-Resolved Async Logic & Validation Scopes

Contracts remain 100% pure and IO-free (zero Tokio, HTTP, or database drivers), while letting hosts supply async side-effect resolvers and separating server-only from client-only validation rules:

1. **Declare host resolver traits cleanly in `*-contract`:** Annotate a trait with `#[export]` (or `#[export(feature = "server")]` to strip it from client builds). Each `async fn` runs on the caller's executor (`asyncio`, Swift `async/await`, Kotlin coroutines, JS `Promise`, Tokio, or a zero-dep Rust poller).
2. **Scope checks cleanly across client & server (`examples/todos`):** Attach `scope(server, resolver = UserStore, feature = "server")` and `scope(client, feature = "client")` to `CreateUserBody`, then express rules in one place:

```rust
#[export(feature = "server")]
pub trait UserStore {
    async fn email_available(&self, email: &str) -> Result<bool, pactum::Error>;
}

#[export(
    scope(server, resolver = UserStore, feature = "server"),
    scope(client, feature = "client")
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserBody {
    #[norm(trim, lowercase)]
    #[check(
        email,
        resolve(server::email_available, code = "EMAIL_TAKEN", reason = "an account with this email already exists")
    )]
    pub email: String,
    #[norm(trim)]
    #[check(string(min = 1, max = 80), client(string(min = 2)))]
    pub display_name: String,
}
```

- **Host adapters (zero boilerplate):**
  - **Python FastAPI (`examples/todos`):** Pass a duck-typed `SqliteUserStore` object (`def email_available(self, email: str) -> tuple[bool, bool | PactumBindError]`) into `await contract.decode_create_user_body_server_async_host(raw, FORMAT, USER_STORE)` via BoltFFI's compiled CPython C-extension wheel.
  - **Rust Axum:** Implement `#[pactum::async_trait] impl UserStore for AppDb` and call `decode_create_user_body_server_async(...)`.
  - **TypeScript / Node.js & Browser (BoltFFI WASM):** Pass a JS object implementing the callback interface (`async` or sync methods); rejected Promises surface cleanly as `PactumBindErrorException` (`tag: "Host"`).
- **Execution & error semantics:**
  - All synchronous checks on a field run first; if a field already has a sync error, its async check is skipped unless `always = true` is set.
  - Validation failures aggregate into `Error::Invalid { issues }` (`422`), whereas host IO/network/exception failures short-circuit immediately as `Error::Host { code, reason }` (`502`/`503`, `PactumBindError::Host` over BoltFFI).
- **Split builds for isomorphic targets (Rust, JS/TS, Swift, Kotlin, Java, Python, C#):** Gate scopes with `feature = "server"` / `feature = "client"` and build separately via `cargo pactum bindgen --features server` and `--features client` so client binaries never carry server traits or schemas.

### Using Multiple Async Resolvers

Each `AsyncValidate<R, Scope>` call takes a single `&R` resolver for one scope, and `pactum` supports three multi-resolver patterns depending on whether you target pure Rust or polyglot BoltFFI:

1. **One resolver per scope on a model (Rust & BoltFFI):** Attach a different resolver trait to each scope (`server`, `client`, or custom scopes like `billing`); each scope generates its own `validate_*_<scope>_async[_host]` and `decode_*_<scope>_async[_host]` entry points.
2. **Multiple trait bounds in one scope (`resolver = A + B`, pure Rust):** `#[pactum(scope(..., resolver = A + B))]` (or unscoped `#[pactum(resolver = A + B)]`) binds a single `&R` implementing all traits in one validation pass (for example, an Axum `AppState` via `PactumAsync<AppState, Server, CheckoutBody>`).
3. **Multiple independent resolver parameters in `#[export] pub async fn` (Rust & BoltFFI):** Pass separate `&dyn Trait` / `Arc<dyn Trait>` arguments; each is bridged as its own BoltFFI callback trait.

```rust
#[export(feature = "server")]
pub trait BillingStore {
    async fn coupon_valid(&self, code: &str) -> Result<bool, pactum::Error>;
}

#[export(feature = "client")]
pub trait ClientCache {
    async fn seen_recently(&self, handle: &str) -> Result<bool, pactum::Error>;
}

pub struct Billing;

// 1. Multiple scopes on one model (Rust & BoltFFI): one resolver trait per scope.
#[export(
    scope(server, resolver = UserStore, feature = "server"),
    scope(client, resolver = ClientCache, feature = "client"),
    scope(billing, scope_type = Billing, resolver = BillingStore, feature = "server")
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct SignupBody {
    #[norm(trim, lowercase)]
    #[check(email, resolve(server::email_available, code = "EMAIL_TAKEN", reason = "email taken"))]
    pub email: String,
    #[check(resolve(client::seen_recently, code = "RECENT_HANDLE", reason = "already queued locally"))]
    pub handle: String,
    #[check(resolve(billing::coupon_valid, code = "INVALID_COUPON", reason = "coupon expired"))]
    pub coupon: String,
}

// 2. Multiple traits in a single scope (pure Rust / Axum): `A + B` on `#[pactum(...)]`.
#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[pactum(scope(server, resolver = UserStore + BillingStore, feature = "server"))]
#[serde(rename_all = "camelCase")]
pub struct CheckoutBody {
    #[norm(trim, lowercase)]
    #[check(email, resolve(server::email_available, code = "EMAIL_TAKEN", reason = "email taken"))]
    pub email: String,
    #[check(resolve(server::coupon_valid, code = "INVALID_COUPON", reason = "coupon expired"))]
    pub coupon: String,
}
// Rust host calls: `pactum::validate_model_async_in::<Server, _, _>(body, &app_state).await`
// (where `AppState` implements both `UserStore` and `BillingStore`).

// 3. Multiple independent resolvers over BoltFFI: `#[export] pub async fn`.
#[export(feature = "server")]
pub async fn check_checkout(
    body: CheckoutBody,
    users: &dyn UserStore,
    billing: &dyn BillingStore,
) -> Result<CheckoutBody, pactum::Error> {
    let body = pactum::validate_model(body)?;
    if !users.email_available(&body.email).await? {
        return Err(pactum::Error::field_invalid("email", "EMAIL_TAKEN", "email taken"));
    }
    if !billing.coupon_valid(&body.coupon).await? {
        return Err(pactum::Error::field_invalid("coupon", "INVALID_COUPON", "coupon expired"));
    }
    Ok(body)
}
```

> **BoltFFI note:** `#[export(scope(..., resolver = ...))]` accepts a single trait path per scope (rejecting `A + B`) because BoltFFI bridges one callback trait per `*_async_host` wrapper. If a non-Rust host needs multiple async lookups inside one `validate_*_async_host` / `decode_*_async_host` call, define a single `#[export] pub trait` declaring those methods directly (supertrait methods are not forwarded across BoltFFI), or orchestrate separate `&dyn Trait` resolvers in an `#[export] pub async fn` as shown above.

---

## Shared Business Logic Across Surfaces

Contracts define what crosses the wire; **business logic outside `pactum::contract!`** lets every surface (web, iOS, Android, desktop, CLI, and backend hosts) share **any pure, deterministic business logic** without duplicating and drifting logic in TypeScript, Swift, Kotlin, Java, Python, or C#:

- **Not just validation:** Share pricing/fee/quota calculations (`wip_remaining`, `evaluate_todo_urgency`), state machines & workflow queries (`allowed_next_columns`), permission/eligibility checks, derived UI state, text/URL parsers (`extract_mentions`, `bookmark_domain`), multi-input policy guards (`validate_card_move`), and live in-memory form validation (`pactum::validate_model`).
- **Module inside a contract crate (`src/logic.rs`):** Export `#[export] pub fn` helpers right next to your contract models (see [examples/todos/contract/src/logic.rs](examples/todos/contract/src/logic.rs) and [examples/peer-chat/contract/src/logic.rs](examples/peer-chat/contract/src/logic.rs)).
- **Standalone `*-logic` crate:** Keep pure domain policies (`define_rule!`, pricing, state machines, WIP limits, eligibility checks) in an FFI-free `*-logic` crate, then re-export them via `#[export] pub fn` wrappers in `*-contract` (see [examples/kanban/logic](examples/kanban/logic) -> [examples/kanban/contract/src/logic.rs](examples/kanban/contract/src/logic.rs)).

```rust
use pactum::{export, validate_model, Error};

/// Deterministic urgency scoring returning a typed derived view (`TodoUrgency`).
#[export]
pub fn evaluate_todo_urgency(
    priority: &str,
    due_date: Option<String>,
    today_ymd: &str,
    completed: bool,
) -> Result<TodoUrgency, Error> {
    todos_logic::evaluate_todo_urgency(priority, due_date, today_ymd, completed)
}

/// Pure state-machine query: returns valid next columns for UI controls and menus.
#[export]
pub fn allowed_next_columns(
    current_column: &str,
    assignee: Option<String>,
    doing_count: u32,
) -> Vec<String> {
    kanban_logic::allowed_next_columns(current_column, assignee, doing_count)
}

/// Multi-input workflow transition guard with structured field-level issues.
#[export]
pub fn validate_card_move(
    from_column: &str,
    to_column: &str,
    assignee: Option<String>,
    doing_count: u32,
) -> Result<String, Error> {
    kanban_logic::validate_card_move(from_column, to_column, assignee, doing_count)
}

/// Live in-memory form/draft validation (no byte serialization overhead).
#[export]
pub fn validate_todo_draft(
    title: &str,
    priority: &str,
    due_date: Option<String>,
    notes: &str,
) -> Result<CreateTodoBody, Error> {
    validate_model(CreateTodoBody {
        title: title.to_string(),
        priority: priority.to_string(),
        due_date: due_date.filter(|d| !d.trim().is_empty()),
        notes: notes.to_string(),
    })
}
```

- **Shared calculations, derived state & UI affordances:** React WASM, Swift, and Kotlin call `evaluateTodoUrgency(...)`, `wipRemaining(doingCount)`, `allowedNextColumns(...)`, `extractMentions(...)`, `bookmarkDomain(...)`, and `validateTodoDraft(...)` directly in memory with zero HTTP round-trips so badges, disabled buttons, quotes, and parsed outputs always match the backend.
- **Identical server execution:** ASP.NET Core (`KanbanContract.ValidateCardMove`), Python FastAPI (`contract.evaluate_todo_urgency`), Java, and Node.js WASM (`contract.extractMentions` / `contract.validateDirectMessage`) call the exact same Rust functions so client state, calculations, and server enforcement never diverge.
- **`#[pactum::export]` vs direct `#[boltffi::export]`:**
  - **`#[pactum::export]` (Recommended, especially for `pactum::Error` bridging and feature-gated builds):** Supports `&str`, `&[T]`, `&T`, owned values, `Option<T>`, `Vec<T>`, `#[export]` structs/enums, `FieldIssue` / `Vec<FieldIssue>`, and `Result<T, Error>`. Automatically generates feature-gated BoltFFI scaffolding (`feature = "boltffi"`) covering Swift, Kotlin, Java, C#, Python, Browser WASM, and Node.js WASM from one attribute.
  - **Direct `#[boltffi::export]` (or `#[cfg_attr(feature = "boltffi", ::boltffi::export)]`):** Works out of the box alongside `pactum::setup_boltffi!()` for pure functions and stateful objects (see `bookmark_domain` in [examples/bookmarks/contract/src/lib.rs](examples/bookmarks/contract/src/lib.rs)).

---

## Target Compatibility Matrix

> **Legend:** ✅ Supported natively · ⚠️ Partial / server-side only · ❌ Unsupported (static schema outlier)

| Target | Codecs (`JSON` &amp; `MsgPack`) | Typed `Endpoint` Routes | `#[norm]` &amp; `#[constraint]` | `#[pactum::export] fn` *(Shared Business Logic)* | Scoped &amp; Async (`#[export] trait` / `resolve`) | Direct `#[boltffi::export] fn` |
|---|---|---|---|---|---|---|
| **Rust** (`rlib`) | ✅ Both | ✅ `Endpoint` | ✅ Auto | ✅ Native | ✅ Native (`#[async_trait]`) | ✅ Native |
| **Browser / React (`BoltFFI WASM`)** | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`Promise`) | ✅ Native |
| **Node.js (`BoltFFI WASM`)** | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`Promise`) | ✅ Native |
| **Swift (`iOS / macOS`)** | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`async`) | ✅ Native |
| **Kotlin (`Android / JVM`)** | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`suspend`, direct JNI) | ✅ Native |
| **Java (`JVM`)** | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`CompletableFuture`) | ✅ Native |
| **Python (`CPython C-ext`)** | ✅ Both | ✅ `route_of` | ✅ Auto | ✅ Auto | ✅ Native (`asyncio` + sync callbacks) | ✅ Native |
| **C# (`.NET`)** | ✅ Both | ✅ `RouteOf` | ✅ Auto | ✅ Auto | ✅ Native (`Task`) | ✅ Native |
| **OpenAPI 3.1** *(outlier)* | ⚠️ JSON only | ✅ `paths` + `operationId` | ⚠️ Server-side (`422` + `x-pactum-*`) | ❌ Not executable | ⚠️ Server-side (`422` + `x-pactum-rules` `scope`) | ❌ Not executable |

> **Why OpenAPI 3.1 is the only outlier:** OpenAPI 3.1 is a static JSON/YAML contract description rather than an executable runtime. Zero-WASM OpenAPI clients cannot run `#[norm]` normalizers, `#[constraint]` expressions, or `#[export] pub fn` shared business logic (such as calculations, state transitions, permissions, derived UI state, or live form validation) in the browser; they rely on the server's Rust `decode_*` and logic pass, handling structured `422` `{ code, reason, issues }` responses (see [examples/contacts](examples/contacts)).

### Serde Wire-Key Fidelity

`FieldIssue.field`, `ModelSchema`, JSON Schema, and OpenAPI 3.1 emit the actual **wire keys** declared by `#[serde(rename_all = "...")]` and `#[serde(rename = "...")]`.

> **Tip for internally tagged enums:** Serde applies enum-level `rename_all` to variant names only. Add `#[serde(rename_all = "camelCase")]` to individual struct variants as well so their fields serialize in camelCase and match schema/issue keys.

---

## Codecs, Envelopes & Schema Exports

```rust
pactum::encode(value, Format::Binary, max_frame_bytes)?;
pactum::decode::<CreateBookingBody>(bytes, Format::Json, max_frame_bytes)?;
pactum::decode_with::<CreateBookingBody>(bytes, Format::Json, max_frame_bytes, &ctx)?;
```

- **`Format::Binary`:** MessagePack named maps (`rmp_serde::to_vec_named`). Unknown fields are ignored; pair with `#[serde(default)]` for backwards/forwards schema evolution.
- **`Format::Json` & feature flags:** UTF-8 JSON (both `json` and `msgpack` are enabled by default on `pactum` and `pactum-core`). Use `--no-default-features --features msgpack` to build without `serde_json`, `--no-default-features --features json` to build without `rmp-serde`, or `--no-default-features` for validation/catalog primitives only. `contract!`'s JSON/OpenAPI/TypeScript/agent-tools renderers are gated on the `json` feature.
- **Pre-decode inspection:** `peek_string_field(bytes, format, "id")` extracts a top-level string field via streaming deserialization without validating the full payload (bounded by `DEFAULT_PEEK_MAX_BYTES`, 512 KiB), and `peek_string_field_bounded(bytes, format, "id", max_frame_bytes)` sets an explicit frame-size limit.
- **Opt-in WebSocket envelopes:** `ClientEnvelope<C>` (`{ id, command }`) and `ServerEnvelope<R, E>` (`Reply`, `Event`, `Error { id, code, reason, issues }`).
- **Schema & catalog renderers:**
  - `contract_idl_json()`: Full contract IR (`ContractCatalog`) for CI diffs and offline tooling.
  - `contract_json_schema()`: JSON Schema Draft 2020-12 (`$defs`, `pattern`, numeric/string/array bounds, and `x-pactum-*` metadata).
  - `contract_openapi_json()`: OpenAPI 3.1.0 spec combining passive `operations` routes, schemas, and structured `422` validation error payloads.
  - `contract_agent_tools_json()`: Function/RPC parameter-schema JSON definitions derived from `commands` and `operations`.
  - `contract_typescript()`: Standalone TypeScript declarations (`.d.ts`) for models, discriminated command/event unions, reply maps, and `ContractOperations`.
  - `contract_typescript_client()`: Thin, transport-agnostic typed TypeScript client (`.ts`) backed by the zero-dependency [`pactum-client`](packages/pactum-client) runtime package for HTTP operations (`PactumTransport<RequestOptions>` + default `createFetchTransport` with `HeadersInit`, full `RequestInit`/`credentials`, `PactumHttpError`, `CONTRACT_ROUTES`, `ContractRouteName`, `ContractClient<RequestOptions>`, `createClient`) and/or WebSocket commands & events (`PactumWsTransport<SendOptions>` + default `createWebSocketTransport`, `PactumClientEnvelope`/`PactumServerEnvelope`/`PactumWsError`, `ContractWsClient<SendOptions>`, `createWsClient`). Pass `--runtime-import <specifier>` to override `pactum-client`.

---

## Host Integration & Client Tracks

### Idiomatic Routing with Typed `Endpoint` & Cross-Framework Paths

Passive `@ METHOD "/path/{id}" = status` metadata (also accepting `:id` or trailing `{*rest}` wildcards) is validated at compile time and exported through `Endpoint` + `route_of(Endpoint) -> PactumRoute` with zero-verbosity defaults (`path` for `/{id}` & `/{*rest}`, `colon_path` for `/:id` & `/*rest`, `pattern` for Go 1.22+ `METHOD /{id}` & `/{rest...}`), plus `route_with(Endpoint, PactumPathStyle)` (`Brace`, `BraceStar`, `BraceDots`, `BracePath`, `ColonStar`, `ColonWildcard`, `Angle`), a `segments` (`Static` | `Param` | `Wildcard`) AST escape hatch, and percent-encoded, traversal-safe `format_path`. OpenAPI 3.1 automatically normalizes `{*rest}` to `{rest}` with `"x-pactum-wildcard": true`.

**C# (ASP.NET Core + BoltFFI):**

```csharp
var createRoute = KanbanContract.RouteOf(Endpoint.CreateCard);

app.MapPost(createRoute.Path, async (HttpRequest req, BoardDb db, BoardHub hub) =>
{
    using var ms = new MemoryStream();
    await req.Body.CopyToAsync(ms);
    var body = KanbanContract.DecodeCreateCardBodyHost(ms.ToArray(), HostFormat.Json);
    var card = db.CreateCard(body);
    return Results.Bytes(
        KanbanContract.EncodeCardViewHost(card, HostFormat.Json),
        "application/json",
        statusCode: createRoute.Status
    );
});
```

**Python (FastAPI + BoltFFI C-extension):**

```python
r = contract.route_of(contract.Endpoint.CREATE_USER)

@app.api_route(r.path, methods=[r.method], status_code=r.status)
async def create_user(request: Request):
    body = contract.decode_create_user_body_host(await request.body(), FORMAT)
    ...

# Explicit wildcard style when needed (FastAPI `{filepath:path}` or Flask `<path:filepath>`):
rf = contract.route_with(contract.Endpoint.READ_FILE, contract.PactumPathStyle.BRACE_PATH)
```

**Rust (Axum + opt-in `pactum-axum` host adapter):**

```rust
let router = Router::new()
    .pactum_route::<ops::ListContacts, _, _>(list_contacts)
    .pactum_route::<ops::CreateContact, _, _>(create_contact)
    .pactum_route::<ops::DeleteContact, _, _>(delete_contact)
    .pactum_openapi("/openapi.json", contract_openapi_json)
    .with_state(app);
```

*(Or bind manually with `Endpoint::CreateContact.path()` and `Endpoint::CreateContact.route()` for any other Rust framework.)*

**TypeScript (Browser & Node.js BoltFFI WASM) & Kotlin:**

```ts
// Browser / Vite
const { method, colonPath } = routeOf(Endpoint.ListTodos); // colonPath -> "/api/users/:user_id/todos"
const path = formatPath(Endpoint.ListTodos, [userId.toString()]);
const res = await fetch(`${api}${path}`, { method });
```

```ts
// Node.js (same BoltFFI WASM package, no native addon crate!)
import * as contract from "../generated/peer_chat_contract_node.js";
await contract.initialized;
const command = contract.decodePeerCommandHost(payload, contract.HostFormat.Json);
const outBytes = contract.encodePeerServerFrameHost(frame, contract.HostFormat.Json);
```

```kotlin
val (_, method, path, _, status) = routeOf(Endpoint.CREATE_GROUP)
```

### Three Client Consumption Tracks

1. **Shared Rust Codec & Logic (BoltFFI):** Swift, Kotlin, Java, C#, Python, and Browser/Node.js WASM apps build native types, run shared `#[export] pub fn` business logic (calculations, state transitions, permissions, derived UI state, parsers, and live form validation), validate on `encode_*_host(...)` before sending bytes, decode replies with `decode_*_host(...)`, and catch structured `PactumBindError::Invalid { code, reason, issues }` directly without parsing JSON strings.
2. **Zero-WASM Typed TypeScript Client (`pactum-client`):** TypeScript frontends, Node/Bun/Deno services, and edge workers run `cargo pactum ts --client` + `npm install pactum-client` to get end-to-end typed HTTP operations (`createClient`) and correlated WebSocket command/event sessions (`createWsClient`) with traversal-safe URLs and structured `PactumHttpError` / `PactumWsError` handling, while relying on the server's Rust `decode_*` and shared business-logic pass (see [examples/contacts/client-ts](examples/contacts/client-ts)).
3. **Zero-WASM OpenAPI 3.1 Consumers (language-agnostic static spec):** Frontends or third-party services in any language fetch `/openapi.json` (or run `cargo pactum openapi`), resolve routes by `operationId`, and rely on the server's Rust `decode_*` and shared business-logic pass for calculations, domain rules, normalization, and structured `422` `{ code, reason, issues }` error responses (see [examples/contacts/client-openapi](examples/contacts/client-openapi)).

---

## CLI (`cargo-pactum`)

`cargo install cargo-pactum` provides `cargo pactum <cmd>` (and `pactum <cmd>`) with `clap`-powered help (`--help` / `-V` on every subcommand):

```bash
# Scaffold a contract workspace (or add to an existing Rust/polyglot repo) + agent skill
cargo pactum init [name] [--with-logic] [--targets wasm,python]   # also writes pactum.toml for the chosen targets

# Add a model, operation, command, rule, or pure logic function
cargo pactum add operation create_item --method POST --path "/api/items" --body CreateItemBody --response ItemView --status 201
cargo pactum add operation get_item --method GET --path "/api/items/{id}" --response ItemView --params ItemParams --query ItemQuery --headers ItemHeaders --errors 404,409

# Build & generate BoltFFI bindings (single target or all `[[target]]` entries in `pactum.toml`)
cargo pactum bindgen --lang <python|kotlin|swift|java|cs|wasm> [--features <csv>] [--out <dir>] [--lib-out <dir>] [--python <exe>] [--release]
cargo pactum bindgen --all [--only <csv>]

# Install the `.agents/skills/pactum/` skill offline (`--migration` for BoltFFI upgrade skill, `--all` for both)
cargo pactum skill [--dir <path>] [--global] [--claude] [--migration | --all]

# Expand globbed workspace members (honoring exclude), check default + optional feature
# dep trees for banned IO crates (with `[check]` overrides in `pactum.toml`), and AST-check .rs files
cargo pactum check [--dir <path>] [--skill <dir>] [-p <crate>]

# Diagnose Rust MSRV, target toolchains, BoltFFI alignment, and pactum.toml health
cargo pactum doctor [--dir <path>] [--config <pactum.toml>] [--json]

# Watch contract/logic crates and incrementally re-run check, [[artifact]] outputs, and [[target]] bindgens
cargo pactum dev [--artifacts-only] [--only <csv>] [--no-check] [--once]

# Extract ContractCatalog IDL JSON directly from a contract crate (cached runner; pass `--no-cache` to bypass)
cargo pactum idl [-p <crate>] [--features <csv>] [--out contract.idl.json] [--no-cache]

# Detect breaking vs non-breaking changes (file-to-file or against a git branch/tag/commit; exits 1 on breaking)
cargo pactum diff [--refine <type>]... <old.idl.json> <new.idl.json>
cargo pactum diff --against <git-ref> [<tracked.idl.json> | -p <crate>]

# Render JSON Schema, Agent Tools, TypeScript, typed TS fetch client, or OpenAPI 3.1 (from an IDL file OR directly via `-p <crate>`)
cargo pactum schema [<idl.json> | -p <crate>] [--format json-schema|agent-tools|typescript|typescript-client] [--out <file>]
cargo pactum typescript [<idl.json> | -p <crate>] [--client [--types-import ./types]] [--out <file>]   # alias: `ts`
cargo pactum openapi [<idl.json> | -p <crate>] [--routes <routes.json>] [--out <file>]
```

---

## Workspace Crates & Examples

### Crates

| Crate | Role |
|---|---|
| `crates/pactum` | Single-import facade (`Model`, `Error`, `Format`, `Operation`, `setup_boltffi!`) |
| `crates/pactum-axum` | Opt-in Axum 0.8 host adapter (compile-time typed `pactum_route`, `OpInput`, JSON/MsgPack negotiation, `PactumError`) |
| `crates/pactum-syntax` | Shared `syn`/`quote` expansion engine for `Model`, `#[pactum_rule]`, `define_rule!`, and `scope(...)` parsing |
| `crates/pactum-annotations` | Normalizers, composable checks, `define_rule!` support traits, `CivilDate`, `ValidationContext`, and schemas |
| `crates/pactum-annotations-macros` | `#[derive(Model)]`, `#[pactum_rule]`, `define_rule!` |
| `crates/pactum-core` | MessagePack/JSON codec (`msgpack` / `json` features), envelopes, path AST, catalog, IDL, JSON Schema, OpenAPI 3.1 |
| `crates/pactum-macros` | `#[export]`, `#[describe]`, and `pactum::contract!` |
| `crates/cargo-pactum` | `cargo-pactum` / `pactum` CLI (`init`, `add`, `bindgen`, `skill`, `check`, `doctor`, `dev`, `idl`, `diff`, `schema`, `typescript`/`ts`, `openapi`) |
| `packages/pactum-client` | Zero-dependency `pactum-client` TypeScript HTTP & WebSocket runtime for generated clients |

### Examples

| Example | Transport | Host Stack | Client Stack |
|---|---|---|---|
| [examples/peer-chat](examples/peer-chat) | WebSocket | Node.js (BoltFFI WASM + shared `validate_direct_message` / `extract_mentions`) + SQLite | Android (Kotlin Compose, direct JNI), iOS (SwiftUI) |
| [examples/todos](examples/todos) | HTTP | Python FastAPI (BoltFFI C-extension wheel, `Endpoint`, `route_of`, `/openapi.json`, `SqliteUserStore` async `server` scope via `--features server`) + SQLite | React (BoltFFI WASM via `--features client`, live `validate_todo_draft` / `evaluate_todo_urgency`, `encodeCreateUserBodyClientHost`) |
| [examples/group-chat](examples/group-chat) | HTTP + WebSocket | Rust Axum (`Endpoint`) + SQLite | React (BoltFFI WASM), Kotlin, SwiftUI |
| [examples/bookmarks](examples/bookmarks) | HTTP | Node.js (BoltFFI WASM, shared with React, `Endpoint` + `/openapi.json`) + SQLite | React (BoltFFI WASM + `#[boltffi::export] bookmark_domain`) |
| [examples/contacts](examples/contacts) | HTTP + OpenAPI 3.1 | Rust Axum (`Endpoint` + `/openapi.json`) + SQLite | TypeScript (`client-ts` generated `pactum-client` consumer + `client-openapi` zero-WASM OpenAPI consumer) |
| [examples/kanban](examples/kanban) | HTTP + WebSocket | ASP.NET Core (C# BoltFFI `Endpoint` + `kanban-logic` WIP/transition guards) + SQLite | React (BoltFFI WASM + WS + live `validate_card_draft` / `allowed_next_columns`) |

---

## Development, Publishing & Verification

- **Toolchain:** Rust `1.90+` (`rust-version = "1.90"`).
- **Dependency policy:** FFI crates use exact `=` pins (`boltffi = "=0.33.2"`, `@boltffi/runtime@0.33.2`, `boltffi_cli` `0.33.2`) so scaffolding matches bindgen; pure-Rust dependencies use standard SemVer ranges.
- **Docs & policies:** See [CHANGELOG.md](CHANGELOG.md), [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md), and [PUBLISHING.md](PUBLISHING.md) (automated publishing via [scripts/publish.sh](scripts/publish.sh)).

```bash
# Run workspace unit and doc tests
cargo test --workspace && cargo test --doc --workspace

# Check contract crate isolation
cargo run -p cargo-pactum -- check

# Regenerate all BoltFFI targets declared in pactum.toml (Python, C#, Swift, Kotlin, Browser & Node WASM)
bash scripts/generate-bindings.sh

# Verify Rust tests, clippy, feature isolation, Python FastAPI tests, and TS typechecks
bash scripts/verify-examples.sh --offline-only

# Full end-to-end verification (also boots live Node WASM, Axum, and OpenAPI consumer integration tests)
bash scripts/verify-examples.sh
```

## License

Apache-2.0
