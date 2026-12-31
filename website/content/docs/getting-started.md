---
title: Quick Start & Setup
description: Install cargo-pactum, scaffold a zero-IO contract workspace, and author your first polyglot Rust contract.
section: Start
order: 3
keywords:
  - cargo-pactum install
  - rust contract setup
  - scaffold boltffi wasm project
  - rust workspace contract crate
  - createbookingbody pactum example
---

`pactum` adapts to brand-new repositories, existing non-Rust polyglot codebases, and existing Rust workspaces.

## Prerequisites by Target

| Target | Required Tooling | Notes |
|---|---|---|
| **Core (Rust)** | Rust `1.90+` & `cargo` | Required for all contract & logic crates |
| **CLI (`cargo-pactum`)** | `cargo install cargo-pactum` | Installs `cargo pactum` / `pactum` |
| **BoltFFI CLI (`boltffi`)** | `cargo install boltffi_cli --version 0.33.2` | Single pinned bindgen CLI for Swift, Kotlin, Java, C#, Python, Browser & Node.js WASM |
| **Browser & Node.js (`WASM`)** | `rustup target add wasm32-unknown-unknown`, Node.js `18+`, optional `wasm-opt` | One package (`bundler.js`, `web.js`, `node.js`); `package.json` needs `@boltffi/runtime@0.33.2`, `typescript`, and `@types/node` |
| **Python (`BoltFFI`)** | Python `3.10+` with `pip` | Builds a native CPython C-extension wheel |
| **Swift / Kotlin / Java / C#** | Target SDK (`Xcode`, `Android NDK`, `JDK`, `.NET 8+`) | Direct C ABI / JNI / P/Invoke bindings |
| **TypeScript Client (`pactum-client`)** | `npm install pactum-client` | Zero-WASM typed HTTP & WS client via `cargo pactum ts --client` |
| **OpenAPI 3.1** | None | Serve `contract_openapi_json()` or run `cargo pactum openapi` |

## 1. Install the CLI and Agent Skill

```bash
# Install the CLIs
cargo install cargo-pactum
cargo install boltffi_cli --version 0.33.2

# Install the Agent Skill for Claude Code, Cursor, Codex, Antigravity, Gemini CLI
npx skills add kevinrodriguez-io/pactum

# Or install the exact same embedded skill offline via the CLI
cargo pactum skill
```

## 2. Scaffold a Workspace

### Option A: New project or existing non-Rust repo

Use this when your repo has Python, Node.js, ASP.NET Core, Java, React/TS, Swift, or Kotlin apps with no `Cargo.toml` yet:

```bash
cargo pactum init my-app --dir my-app --with-logic --targets wasm
```

This creates a clean zero-IO workspace alongside your existing backend and clients:

```text
my-app/
├── Cargo.toml                 # Workspace + [profile.release] + [profile.wasm]
├── pactum.toml                # [[target]] entries for `cargo pactum bindgen --all`
├── .agents/skills/pactum/     # Embedded agent skill (omit with `--no-skill`)
├── logic/                     # Pure FFI-free `my-app-logic` crate (`--with-logic`)
└── contract/                  # `my-app-contract` (`cdylib` + `staticlib` + `rlib`, feature-gated `boltffi`)
    ├── Cargo.toml
    ├── src/{lib.rs, logic.rs}
    └── tests/roundtrip.rs
```

Whenever `--targets` is non-empty (`python`, `swift`, `kotlin`, `java`, `cs`, `wasm`), `init` writes a ready-to-run `pactum.toml` with one `[[target]]` per requested target. One BoltFFI WASM package covers both browser frontends and Node.js servers.

### Option B: Existing Rust workspace or single-crate repo

Run inside your repository root:

```bash
cargo pactum init billing --with-logic
```

- **Existing `[workspace]`:** Creates `crates/billing-contract` (and `crates/billing-logic`) and inserts only the new paths into `[workspace].members` without touching existing crates.
- **Single-package `[package]`:** Creates `crates/billing-contract` and appends `[workspace]`. Add `billing-contract = { path = "crates/billing-contract" }` to your server crate's `[dependencies]`.

### Option C: Existing shared Rust core

Already using `rust-domain`, hand-rolled FFI, `wasm-bindgen`, or a `serde` DTO crate? See [Migrating Existing Rust Cores](/docs/existing-rust-cores) for incremental adoption without rewriting mobile pipelines.

## 3. Manual Crate Setup (`Cargo.toml`)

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

**Polyglot BoltFFI contract crate** (feature-gates `boltffi` so pure-Rust tests stay fast and FFI-free):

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
async-trait = "0.1" # Only needed if exporting async callback traits
boltffi = { version = "=0.33.2", optional = true }
pactum = "0.8"
serde = { version = "1.0", features = ["derive"] }
```

## 4. Author Your First Contract (`src/lib.rs`)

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

## 5. Verify & Generate Bindings

```bash
# Run tests and enforce zero-IO contract boundaries
cargo test --workspace
cargo pactum check

# Generate bindings for any target (or `--all` using pactum.toml)
cargo pactum bindgen --lang python --features server --out backend/generated
cargo pactum bindgen --lang wasm   --out frontend/src/generated --release
cargo pactum ts -p bookings-contract --client --out frontend/src/api.generated.ts
```

See [Testing in Rust](/docs/testing) for round-trip, `ValidationContext`, async mock resolver, and schema snapshot test patterns.
