---
title: Migrating Existing Rust Cores
description: Incrementally standardize rust-domain, hand-rolled FFI, wasm-bindgen, or serde DTO crates onto pactum and BoltFFI without a rewrite.
section: Hosts & Clients
order: 16
keywords:
  - migrate rust-domain to pactum
  - unify browser and nodejs wasm boltffi
  - standardize hand-rolled ffi rust crate
  - wasm-bindgen to boltffi pactum
  - boltffi 0.33.2 setup_boltffi migration
---

If you already built an application around a pure, zero-IO shared Rust core (especially using [`kevinrodriguez-io/rust-domain`](https://github.com/kevinrodriguez-io/rust-domain), hand-rolled FFI bindings, a `wasm-bindgen` domain crate, or a `serde` DTO crate), you do **not** need a rewrite to adopt `pactum`.

Both architectures share the same foundational discipline:

- **Zero-IO Rust core:** Business rules, state transitions, calculations, and validation live once in Rust and stay 100% testable with `cargo test` (no database, HTTP client, or device/simulator needed).
- **Host-owned IO & native UI:** Apple (SwiftUI), Android (Jetpack Compose), web frontends, and backend hosts own persistence, networking, queues, and UI.
- **Exact FFI pinning & IDE safety:** FFI crates use exact `=` pins (`boltffi = "=0.33.2"`) so scaffolding and generated bindings never skew, and coding agents never hand-edit Xcode (`project.pbxproj`) or Android Studio (`.idea/`) project files.

What `pactum` standardizes on top of that foundation:

- **Declarative normalization & validation:** `define_rule!`, `#[norm]`, `#[check]`, and `#[constraint]` replace ad-hoc field validation and flat error strings with structured `FieldIssue` errors (`code`, `reason`, `issues`).
- **Dual-format wire codecs & typed routes:** MessagePack + JSON codecs (`Format::Binary` / `Format::Json`), `Endpoint` route metadata (`route_of`, `route_with`, traversal-safe `format_path`), and WebSocket envelopes.
- **Generated schemas & breaking-change detection:** JSON Schema (Draft 2020-12), OpenAPI 3.1, agent tool schemas, and `cargo pactum diff` in CI.
- **Unified JS/TS surface (no separate Node addon crate):** BoltFFI's WASM/TypeScript package (`bundler`, `web`, and `nodejs` entrypoints) serves both browser frontends and Node.js servers from the same contract crate — no separate native Node addon or mirror structs to maintain.
- **Client/server validation scopes & broad polyglot targets:** `scope(server, ...)` / `scope(client, ...)` across Swift, Kotlin, Java, C#, Python, Browser/Node.js WASM, and OpenAPI 3.1.

---

## Side-by-Side: `rust-domain` vs `pactum`

| Concern | `rust-domain` baseline | `pactum` standard |
|---|---|---|
| **Crate role** | `core/` (`cdylib` + `staticlib`) | `*-logic` (FFI-free pure logic) + `*-contract` (`cdylib` + `staticlib` + `rlib`), or a combined `*-contract` |
| **BoltFFI scaffolding** | `boltffi::scaffolding!()` | `#[cfg(feature = "boltffi")] pactum::setup_boltffi!()` (invokes `::boltffi::scaffolding!()` and registers `PactumBindError` + `From<UnexpectedFfiCallbackError>`) |
| **Validation & errors** | Manual checks returning `CoreError::Invalid { reason }` | `define_rule!`, `#[norm]`, `#[check]`, `#[constraint]` -> structured `Error::Invalid { code, reason, issues }` (`PactumBindError::Invalid`) |
| **Node.js & Browser layer** | Separate native addon mirror structs + browser WASM glue | Single BoltFFI WASM/TypeScript package (`cargo pactum bindgen --lang wasm`) with `bundler.js`, `web.js`, and `node.js` entrypoints |
| **Host async lookups** | Host pulls DB rows and passes owned values into Rust | Keep host-side pull for DB/queues; use `#[pactum::export] pub trait` + `scope(server, ...)` for async validation/policy checks |
| **Purity enforcement** | Manual `cargo tree \| grep -i -E '...'` | `cargo pactum check [-p <crate>]` checks default and optional feature dependency trees plus `syn` AST inspection (ignoring `#[cfg(test)]`, comments, string literals, and unrelated domain identifiers) |
| **Schemas, routes & diffs** | Manual / none | `contract_openapi_json()`, `contract_json_schema()`, `contract_idl_json()`, `Endpoint` / `route_of`, `cargo pactum diff` |
| **Targets** | Swift, Kotlin, optional Node.js | Rust, Swift, Kotlin, Java, C#, Python, Browser & Node.js WASM, OpenAPI 3.1 |

---

## Choosing Your Adoption Topology

You can standardize incrementally, one endpoint, command, or model at a time.

### Option A: Wrap `core/` alongside a new `*-contract` crate (lowest risk)

Keep your existing `core/` crate untouched in the `*-logic` role, and add `crates/<app>-contract` (`cargo pactum init <app>`) in front of it:

```text
Cargo.toml                    # [workspace] members = ["core", "crates/myapp-contract", ...]
core/                         # Existing pure domain (ensure `rlib` in crate-type)
crates/myapp-contract/        # New pactum crate depending on `core`
  src/lib.rs                  #   Wire Models, define_rule!, Endpoint operations, #[pactum::export] facades
```

Use this when `core/` already has existing mobile call sites you do not want to touch yet, or when you want strict separation between FFI-free domain logic and wire contracts.

### Option B: Standardize `core/` in-place

Add `pactum` directly to `core/` so wire models, normalization rules, `Endpoint` descriptors, and existing `#[boltffi::export]` objects live in one crate:

```text
Cargo.toml                    # [workspace] members = ["core", ...]
core/
  Cargo.toml                  # crate-type = ["cdylib", "staticlib", "rlib"], pactum = "0.8"
  src/lib.rs                  # #[cfg(feature = "boltffi")] pactum::setup_boltffi!() + Model + contract!
```

Existing `#[boltffi::export]`, `#[boltffi::data]`, `boltffi::custom_type!`, and stateful exported structs continue to work alongside `pactum`.

---

## Before / After Examples

### 1. `Cargo.toml` and `src/lib.rs` (Option B)

```toml
[lib]
crate-type = ["cdylib", "staticlib", "rlib"]

[features]
default = []
boltffi = ["dep:boltffi"]

[dependencies]
async-trait = "0.1" # Only required if exporting async callback traits
boltffi = { version = "=0.33.2", optional = true }
pactum = "0.8"
serde = { version = "1.0", features = ["derive"] }
```

In `src/lib.rs`, replace `boltffi::scaffolding!();` with `pactum::setup_boltffi!();`. **Never call both**, because `pactum::setup_boltffi!()` invokes `::boltffi::scaffolding!()` internally and defines `PactumBindError` (including `From<boltffi::UnexpectedFfiCallbackError>`):

```rust
#[cfg(feature = "boltffi")]
pactum::setup_boltffi!();
```

### 2. Ad-Hoc Validation -> `define_rule!`, `#[derive(Model)]`, `#[export]`, `contract!`

```rust
use pactum::{contract, define_rule, export, validate_model, Error, Model};
use serde::{Deserialize, Serialize};

define_rule! {
    pub rule handle: String => [
        norm(trim, lowercase),
        check(string(min = 2, max = 32), charset("a-z0-9_-")),
    ];
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct CreateAccountBody {
    #[check(rule = handle)]
    pub handle: String,
    #[norm(trim, lowercase)]
    #[check(email)]
    pub email: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct AccountView {
    pub id: String,
    pub handle: String,
}

/// Shared pure validation usable directly in Swift, Kotlin, Java, C#, Python, Browser, and Node.js
#[export]
pub fn validate_account_draft(handle: &str, email: &str) -> Result<CreateAccountBody, Error> {
    validate_model(CreateAccountBody {
        handle: handle.to_string(),
        email: email.to_string(),
    })
}

contract! {
    name: "accounts",
    operations: [
        create_account(CreateAccountBody) -> AccountView @ POST "/api/accounts" = 201,
    ],
    models: [CreateAccountBody, AccountView],
}
```

Clients receive structured `PactumBindError::Invalid { code, reason, issues }` with per-field wire keys (`handle`, `email`), while servers get `decode_create_account_body`, `Endpoint::CreateAccount`, JSON Schema, OpenAPI 3.1, and `cargo pactum diff` snapshots for free.

### 3. Unified Node.js + Browser Surface via BoltFFI WASM

Instead of maintaining a separate native addon crate with mirror structs for Node.js, generate one BoltFFI WASM package:

```bash
cargo pactum bindgen --lang wasm --crate myapp-contract --out backend-node/generated
```

And import the Node entrypoint directly in ESM TypeScript:

```ts
import * as contract from "../generated/myapp_contract_node.js";

await contract.initialized;
const body = contract.decodeCreateAccountBodyHost(rawBytes, contract.HostFormat.Json);
```

---

## BoltFFI Version Alignment

Pin `boltffi = "=0.33.2"` in `Cargo.toml`, install the matching `boltffi` CLI (`0.33.2`), and pin `"@boltffi/runtime": "0.33.2"` in JS/TS apps. Whenever you upgrade BoltFFI, regenerate bindings across all targets in the same commit and verify with `cargo pactum doctor`.

---

## What Stays Unchanged from `rust-domain`

Do **not** undo these mobile and server host invariants during standardization:

- **IDE project ownership:** Never create or edit `project.pbxproj`, `.xcodeproj`, `.xcworkspace`, `.xcscheme`, or `.idea/`. Keep human-created IDE targets and plain-text `Package.swift` / `*.gradle.kts` / Cargo edits.
- **Android NDK:** Use `cargo pactum bindgen --lang kotlin --out ... --lib-out .../jniLibs` (or `boltffi pack android`) with `ANDROID_NDK_HOME` set so BoltFFI compiles `jni/jni_glue.c` and links the Rust `staticlib` into `jniLibs/<abi>/lib<crate>.so` (no JNA dependency needed — BoltFFI uses direct JNI).
- **Apple XCFramework:** Keep `staticlib` in `[lib].crate-type` (use `cargo pactum bindgen --lang swift` or `boltffi pack apple` for XCFramework/SPM packaging).
- **Host IO & queues:** Keep Room/SwiftData/SQLite/Postgres in the host, keep BullMQ (`maxmemory-policy=noeviction`, idempotent job execution), and keep process-scoped APNs/FCM clients.

---

## Other Similar Existing Setups

- **Existing Rust `serde` DTO workspace (`axum` / `actix-web` + `ts-rs` / `typeshare`):** Derive `Model`, add `define_rule!`, `#[norm]`, `#[check]`, and `contract!` to your shared DTO crate to gain normalization, structured `422` `FieldIssue` errors, typed `Endpoint` routes, `contract_openapi_json()`, `cargo pactum diff`, and optional BoltFFI bindings without touching your web framework handlers.
- **Existing `wasm-bindgen` shared logic crate:** Move or keep pure domain logic in an FFI-free `*-logic` crate, and wrap exported types/functions in `*-contract` with `#[pactum::export]` so the exact same Rust logic compiles to Browser & Node.js WASM, Swift, Kotlin, Java, C#, and Python.

---

## Incremental Migration Checklist

1. **Verify purity first:** `cargo pactum check -p <your-core-crate>` (confirm zero DB/HTTP/runtime dependencies).
2. **Choose topology:** Option A (wrap alongside) vs Option B (in-place).
3. **Wire `pactum` & BoltFFI:** Add `rlib` to `crate-type`, add `pactum = "0.8"` and `boltffi = { version = "=0.33.2", optional = true }`, and use `#[cfg(feature = "boltffi")] pactum::setup_boltffi!()`.
4. **Migrate one boundary:** Convert one high-churn request/command DTO to `Model` + `define_rule!` + `Endpoint` + Rust round-trip test.
5. **Consolidate JS/TS:** Replace custom Node addons or browser wrappers with `cargo pactum bindgen --lang wasm`.
6. **Lock in CI:** Run `cargo test --workspace`, `cargo pactum check -p <crate>`, and `cargo pactum diff old.idl.json new.idl.json`.

See also the [CLI Reference](/docs/cli) and [Quick Start & Setup](/docs/getting-started).
