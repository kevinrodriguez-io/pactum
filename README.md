<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kevinrodriguez-io/pactum/main/assets/hero-dark.svg">
  <img alt="pactum: Transport-free Rust contracts, shared business logic &amp; polyglot codecs" src="https://raw.githubusercontent.com/kevinrodriguez-io/pactum/main/assets/hero-light.svg" width="880">
</picture>

<br/>

[![Crates.io](https://img.shields.io/crates/v/pactum?style=flat-square&color=ea580c)](https://crates.io/crates/pactum)
[![docs.rs](https://img.shields.io/docsrs/pactum?style=flat-square&color=0284c7)](https://docs.rs/pactum)
[![npm pactum-client](https://img.shields.io/npm/v/pactum-client?style=flat-square&color=cb3837&label=pactum-client)](https://www.npmjs.com/package/pactum-client)
[![Stars](https://img.shields.io/github/stars/kevinrodriguez-io/pactum?style=flat-square&color=eab308)](https://github.com/kevinrodriguez-io/pactum/stargazers)
[![Rust 1.90+](https://img.shields.io/badge/rust-1.90%2B-ea580c?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![OpenAPI 3.1](https://img.shields.io/badge/OpenAPI-3.1-6ba539?style=flat-square&logo=openapiinitiative&logoColor=white)](https://spec.openapis.org/oas/v3.1.0)
[![License](https://img.shields.io/badge/license-Apache--2.0-22c55e?style=flat-square)](https://github.com/kevinrodriguez-io/pactum/blob/main/LICENSE)

**[Documentation](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/index.md)** · **[Interactive Playground](https://github.com/kevinrodriguez-io/pactum/tree/main/website)** · **[Agent Index (`/llms.txt`)](https://github.com/kevinrodriguez-io/pactum/blob/main/README.md)** · **[API Reference (`docs.rs`)](https://docs.rs/pactum)** · **[Examples](https://github.com/kevinrodriguez-io/pactum/tree/main/examples)**

</div>

Define wire models, Zod-style normalization/validation rules, HTTP & WebSocket contracts, and **shared pure business logic** **once** in a zero-IO Rust crate — then run the exact same behavior across **Rust, Browser & Node.js WASM, Swift, Kotlin, Java, Python, C#, and OpenAPI 3.1** via **[BoltFFI](https://github.com/boltffi/boltffi)** (`0.33.2`).

## One Contract, Every Surface

```rust
use pactum::{contract, define_rule, export, Model};
use serde::{Deserialize, Serialize};

#[cfg(feature = "boltffi")]
pactum::setup_boltffi!();

define_rule! {
    pub rule handle: String => [
        norm(trim, lowercase),
        check(string(min = 2, max = 32), charset("a-z0-9_-")),
    ];
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
#[constraint(self.end_at_ms > self.start_at_ms, code = "INVALID_WINDOW", field = "endAtMs", reason = "end time must be after start time")]
pub struct CreateBookingBody {
    #[check(rule = handle)] pub host_handle: String,
    #[norm(trim)] #[check(any(email, phone))] pub reach_at: String,
    pub start_at_ms: i64,
    pub end_at_ms: i64,
}

/// Pure business logic exported to every client and server runtime.
#[export]
pub fn duration_minutes(start_at_ms: i64, end_at_ms: i64) -> i64 {
    end_at_ms.saturating_sub(start_at_ms) / 60_000
}

contract! {
    name: "bookings",
    operations: [create_booking(CreateBookingBody) -> BookingView @ POST "/api/bookings" = 201],
    models: [CreateBookingBody, BookingView],
}
```

Every `#[export]` model and `contract!` emits symmetric codecs (`Format::Json` & `Format::Binary` MessagePack), typed `Endpoint` routes (`route_of`, `format_path`), OpenAPI 3.1, JSON Schema (Draft 2020-12), TypeScript `.d.ts` / `pactum-client`, LLM tool schemas, and structured camelCase `FieldIssue` errors:

```json
{
  "code": "ANY_FAILED",
  "reason": "did not match any allowed check",
  "issues": [
    { "field": "reachAt", "code": "ANY_FAILED", "reason": "did not match any allowed check" },
    { "field": "endAtMs", "code": "INVALID_WINDOW", "reason": "end time must be after start time" }
  ]
}
```

> **Zero-IO boundary:** `*-contract` and `*-logic` crates contain **zero** HTTP routers, DB drivers, async runtimes, `std::{fs,net,process,env}` or `std::os::*` IO, `include*!` embeds, or handler glue (`Controller`, `dispatch`, `ws_channel`), enforced by `cargo pactum check`. Host-resolved async lookups (e.g., DB uniqueness) use `#[pactum::export] pub trait` + `scope(server, resolver = ..., feature = "server")`.

---

## Choose Your Path

| If you want to… | Start here |
|---|---|
| **Build a polyglot app with shared Rust logic** (Swift, Kotlin, Java, C#, Python, Browser & Node.js WASM) | [Quick Start & Setup](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/getting-started.md) · [Shared Business Logic](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/business-logic.md) |
| **Use Rust + Axum with compile-time typed routes** (`pactum-axum`) | [Axum Host Adapter](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/pactum-axum.md) |
| **Consume from TypeScript with zero WASM** (`pactum-client` / OpenAPI 3.1) | [Client Tracks](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/clients.md) · [`pactum-client`](https://www.npmjs.com/package/pactum-client) |
| **Adopt incrementally in an existing Rust core** (`rust-domain`, `serde` DTOs, `wasm-bindgen`) | [Existing Rust Cores](https://github.com/kevinrodriguez-io/pactum/blob/main/docs/existing-rust-cores.md) |
| **Upgrade from UniFFI / NAPI-RS / `ubrn` / Go** | [BoltFFI Migration Guide](https://github.com/kevinrodriguez-io/pactum/blob/main/docs/migrating-to-boltffi.md) · `cargo pactum skill --migration` |

## Quick Start

```bash
# 1. Install the CLI (prebuilt binary via binstall, or `cargo install cargo-pactum`)
cargo binstall cargo-pactum

# 2. Scaffold a zero-IO workspace + pure logic crate + pactum.toml + Agent Skill
cargo pactum init my-app --dir my-app --with-logic --targets wasm

# 3. Verify round-trip tests and zero-IO isolation
cd my-app && cargo test --workspace && cargo pactum check
```

Add `boltffi_cli` (`cargo install boltffi_cli --version 0.33.2`) when generating Swift, Kotlin, Java, C#, Python, or Browser/Node.js WASM bindings via `cargo pactum bindgen --all`.

## Architecture

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kevinrodriguez-io/pactum/main/assets/architecture-dark.svg">
  <img alt="pactum architecture: Zero-IO Rust contracts and shared business logic bridging server hosts and Swift, Kotlin, BoltFFI WASM, and OpenAPI 3.1 clients" src="https://raw.githubusercontent.com/kevinrodriguez-io/pactum/main/assets/architecture-light.svg" width="880">
</picture>

</div>

## Target Compatibility Matrix

> **Legend:** ✅ Supported natively · ⚠️ Server-side only · ❌ Not executable (static schema outlier)

| Target | Codecs (`JSON` &amp; `MsgPack`) | Typed `Endpoint` Routes | `#[norm]` &amp; `#[constraint]` | `#[pactum::export] fn` | Scoped &amp; Async (`trait` / `resolve`) | Direct `#[boltffi::export]` |
|---|---|---|---|---|---|---|
| **Rust** (`rlib`) | ✅ Both | ✅ `Endpoint` | ✅ Auto | ✅ Native | ✅ Native (`#[async_trait]`) | ✅ Native |
| **Browser / React (`BoltFFI WASM`)** | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`Promise`) | ✅ Native |
| **Node.js (`BoltFFI WASM`)** | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`Promise`) | ✅ Native |
| **Swift (`iOS / macOS`)** | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`async throws`) | ✅ Native |
| **Kotlin (`Android / JVM`)** | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`suspend`, direct JNI) | ✅ Native |
| **Java (`JVM`)** | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`CompletableFuture`) | ✅ Native |
| **Python (`CPython C-ext`)** | ✅ Both | ✅ `route_of` | ✅ Auto | ✅ Auto | ✅ Native (`asyncio` + sync callbacks) | ✅ Native |
| **C# (`.NET`)** | ✅ Both | ✅ `RouteOf` | ✅ Auto | ✅ Auto | ✅ Native (`Task`) | ✅ Native |
| **OpenAPI 3.1** *(static spec)* | ⚠️ JSON only | ✅ `paths` + `operationId` | ⚠️ Server-side (`422`) | ❌ Not executable | ⚠️ Server-side (`422` + `scope`) | ❌ Not executable |

## CLI & CI Governance

```bash
cargo pactum add operation create_item --method POST --path "/api/items" --body CreateItemBody --response ItemView --status 201
cargo pactum bindgen --all                     # Build all [[target]] entries in pactum.toml
cargo pactum dev                               # Watch crates, re-check, sync artifacts & bindings
cargo pactum doctor                            # Verify Rust MSRV, BoltFFI 0.33.2 & toolchains
cargo pactum diff --against main -p my-contract # Fail CI on breaking wire/schema changes
cargo pactum ts -p my-contract --client --out src/api.generated.ts
cargo pactum openapi -p my-contract --out openapi.json
```

Drop-in PR check & breaking-change diff comment via GitHub Actions:

```yaml
- uses: kevinrodriguez-io/pactum/.github/actions/pactum-check@main
  with:
    base-ref: main
    crate: contacts-contract
```

## Coding Agents

Install the canonical `pactum` Agent Skills (authoring + BoltFFI `0.33.2` migration) for Claude Code, Cursor, Codex, Antigravity, and Gemini CLI:

```bash
npx skills add kevinrodriguez-io/pactum       # or add `-g` for global install
cargo pactum skill --all                      # offline equivalent embedded in the CLI
```

Documentation Markdown lives in [`website/content/docs`](https://github.com/kevinrodriguez-io/pactum/tree/main/website/content/docs). The canonical Agent Skill is [`SKILL.md`](https://github.com/kevinrodriguez-io/pactum/blob/main/.agents/skills/pactum/SKILL.md).

## Documentation Map

| Guide | What it covers |
|---|---|
| [Why pactum & Comparisons](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/why-pactum.md) | Trade-offs vs Protobuf/gRPC, OpenAPI Generator, tRPC, and Zod |
| [End-to-End Tutorial](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/tutorial.md) | Build a full contract, host, client, test, and diff in 10 minutes |
| [Models, Rules & Validation](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/annotations.md) | `define_rule!`, `#[norm]`, `#[check]`, `#[constraint]`, serde wire-key fidelity |
| [Shared Business Logic](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/business-logic.md) | Pure exports, state machines, draft validation, BoltFFI performance |
| [Scoped & Async Validation](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/scopes-and-async.md) | `server`/`client` scopes, host resolver traits, multiple resolvers |
| [Codecs, Envelopes & Schemas](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/codecs-and-schemas.md) | MessagePack/JSON, WS envelopes, real OpenAPI/JSON Schema/`.d.ts` outputs |
| [Error Reference](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/errors.md) | `Error`, `PactumBindError`, all built-in error codes, cross-language catches |
| [Backend Hosts & Routing](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/hosts.md) · [`pactum-axum`](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/pactum-axum.md) | `Endpoint`, 7 `PathStyle`s, Axum, Python, C#, Node.js, Java |
| [Client Tracks](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/clients.md) | BoltFFI (Swift/Kotlin/WASM), zero-WASM `pactum-client`, OpenAPI 3.1 |
| [Testing in Rust](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/testing.md) | Round-trips, `ValidationContext`, mock async resolvers, schema snapshots |
| [CLI & `pactum.toml` Reference](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/cli.md) | Every subcommand, full `pactum.toml` schema, banned IO crates & AST rules |
| [Troubleshooting & Pitfalls](https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/troubleshooting.md) | Common serde, BoltFFI, scoping, and WASM gotchas and fixes |

## Crates & Examples

| Crate / Package | Role |
|---|---|
| [`pactum`](https://crates.io/crates/pactum) | Single-import facade (`Model`, `Error`, `Format`, `Operation`, `setup_boltffi!`) |
| [`pactum-axum`](https://crates.io/crates/pactum-axum) | Opt-in Axum 0.8 host adapter (`pactum_route`, `OpInput`, `PactumError`) |
| [`pactum-core`](https://crates.io/crates/pactum-core) | Codecs (`json`/`msgpack`), envelopes, path AST, IDL, JSON Schema, OpenAPI 3.1, TS |
| [`pactum-annotations`](https://crates.io/crates/pactum-annotations) | Normalizers, checks, `CivilDate`, `ValidationContext`, schemas |
| [`pactum-annotations-macros`](https://crates.io/crates/pactum-annotations-macros) · [`pactum-macros`](https://crates.io/crates/pactum-macros) · [`pactum-syntax`](https://crates.io/crates/pactum-syntax) | Derive, rule, export, and `contract!` proc-macros |
| [`cargo-pactum`](https://crates.io/crates/cargo-pactum) | CLI (`init`, `add`, `bindgen`, `skill`, `check`, `doctor`, `dev`, `idl`, `diff`, `schema`, `ts`, `openapi`) |
| [`pactum-client`](https://www.npmjs.com/package/pactum-client) | Zero-dependency TypeScript HTTP & WebSocket runtime |

| Example | Transport | Host | Clients |
|---|---|---|---|
| [examples/peer-chat](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/peer-chat) | WebSocket | Node.js (BoltFFI WASM) | Android (Kotlin Compose, JNI), iOS (SwiftUI) |
| [examples/todos](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/todos) | HTTP | Python FastAPI (C-ext, async scope) | React (BoltFFI WASM `--features client`) |
| [examples/group-chat](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/group-chat) | HTTP + WS | Rust Axum (`Endpoint`) | React (WASM), Kotlin, SwiftUI |
| [examples/bookmarks](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/bookmarks) | HTTP | Node.js (shared WASM + `/openapi.json`) | React (BoltFFI WASM + `#[boltffi::export]`) |
| [examples/contacts](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/contacts) | HTTP + OpenAPI | Rust Axum (`pactum-axum`) | TS (`pactum-client`) + OpenAPI consumer |
| [examples/kanban](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/kanban) | HTTP + WS | ASP.NET Core (C# + `kanban-logic`) | React (BoltFFI WASM + WS) |

## Verification & Policies

```bash
cargo test --workspace && cargo test --doc --workspace
cargo run -p cargo-pactum -- check
bash scripts/verify-examples.sh --offline-only
```

[Changelog](https://github.com/kevinrodriguez-io/pactum/blob/main/CHANGELOG.md) · [Contributing](https://github.com/kevinrodriguez-io/pactum/blob/main/CONTRIBUTING.md) · [Security](https://github.com/kevinrodriguez-io/pactum/blob/main/SECURITY.md) · [Publishing](https://github.com/kevinrodriguez-io/pactum/blob/main/PUBLISHING.md) · [Apache-2.0 License](https://github.com/kevinrodriguez-io/pactum/blob/main/LICENSE)
