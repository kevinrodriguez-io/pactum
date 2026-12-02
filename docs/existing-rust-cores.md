# Standardizing Existing Shared Rust Cores onto `pactum`

If you already built an application around a pure, zero-IO shared Rust core — especially using [`kevinrodriguez-io/rust-domain`](https://github.com/kevinrodriguez-io/rust-domain), hand-rolled UniFFI + NAPI-RS bindings, a `wasm-bindgen` domain crate, or a `serde` DTO crate — you do **not** need a rewrite to adopt `pactum`.

Both architectures share the same foundational discipline:

- **Zero-IO Rust core:** Business rules, state transitions, calculations, and validation live once in Rust and stay 100% testable with `cargo test` (no database, HTTP client, or device/simulator needed).
- **Host-owned IO & native UI:** Apple (SwiftUI), Android (Jetpack Compose), web frontends, and backend hosts own persistence, networking, queues, and UI.
- **Exact FFI pinning & IDE safety:** FFI crates use exact `=` pins so scaffolding and generated bindings never skew, and coding agents never hand-edit Xcode (`project.pbxproj`) or Android Studio (`.idea/`) project files.

What `pactum` standardizes on top of that foundation:

- **Declarative normalization & validation:** `define_rule!`, `#[norm]`, `#[check]`, and `#[constraint]` replace ad-hoc field validation and flat error strings with structured `FieldIssue` errors (`code`, `reason`, `issues`).
- **Dual-format wire codecs & typed routes:** MessagePack + JSON codecs (`Format::Binary` / `Format::Json`), `Endpoint` route metadata (`route_of`, `route_with`, traversal-safe `format_path`), and WebSocket envelopes.
- **Generated schemas & breaking-change detection:** JSON Schema (Draft 2020-12), OpenAPI 3.1, agent tool schemas, and `cargo pactum diff` in CI.
- **Zero-mirror Node.js NAPI integration:** `pactum::setup_napi!()` and `#[pactum::export]` eliminate hand-maintained `#[napi(object)]` mirror structs and `From` boilerplate.
- **Client/server validation scopes & broader targets:** `scope(server, ...)` / `scope(client, ...)` plus optional Browser WASM2, Python, Go, and C# targets alongside Swift, Kotlin, and Node.js.

---

## Side-by-Side: `rust-domain` vs `pactum`

| Concern | `rust-domain` baseline | `pactum` standard |
|---|---|---|
| **Crate role** | `core/` (`cdylib` + `staticlib`) | `*-logic` (FFI-free pure logic) + `*-contract` (`cdylib` + `staticlib` + `rlib`), or a combined `*-contract` |
| **UniFFI scaffolding** | `uniffi::setup_scaffolding!()` + manual `From<UnexpectedUniFFICallbackError>` | `#[cfg(feature = "uniffi")] pactum::setup_uniffi!()` (includes `From<UnexpectedUniFFICallbackError>` for `PactumBindError`) |
| **Validation & errors** | Manual checks returning `CoreError::Invalid { reason }` | `define_rule!`, `#[norm]`, `#[check]`, `#[constraint]` -> structured `Error::Invalid { code, reason, issues }` (`PactumBindError::Invalid`) |
| **Node.js NAPI layer** | `node/addon/` or `bindings/napi/` with `#[napi(object)]` mirror structs + `From` impls + round-trip tests | `pactum::setup_napi!()` (`json_to_napi`/`napi_to_json` + `decode_*`/`encode_*`) and `#[pactum::export]` `*_napi` wrappers — no mirror structs |
| **Host async lookups** | Host pulls DB rows and passes owned values into Rust (or `#[uniffi::export(rust, foreign)]`) | Keep host-side pull for DB/queues; use `#[pactum::export] pub trait` + `scope(server, ...)` for async validation/policy checks (`call_async_catch` on Node, `From<UnexpectedUniFFICallbackError>` on UniFFI) |
| **Purity enforcement** | Manual `cargo tree \| grep -i -E '...'` | `cargo pactum check [-p <crate>]` checks both default and non-NAPI feature dependency trees plus `syn` AST inspection (ignoring `#[cfg(test)]`, comments, string literals, and unrelated domain identifiers) |
| **Schemas, routes & diffs** | Manual / none | `contract_openapi_json()`, `contract_json_schema()`, `contract_idl_json()`, `Endpoint` / `route_of`, `cargo pactum diff` |
| **Targets** | Swift, Kotlin, optional Node.js NAPI-RS | Rust, Swift, Kotlin, Node.js NAPI-RS, Browser WASM2, Python, Go, C#, OpenAPI 3.1 |

---

## Choosing Your Adoption Topology

You can standardize incrementally — one endpoint, command, or model at a time.

### Option A — Wrap `core/` alongside a new `*-contract` crate (lowest risk)

Keep your existing `core/` crate untouched in the `*-logic` role, and add `crates/<app>-contract` (`cargo pactum init <app>`) in front of it:

```text
Cargo.toml                    # [workspace] members = ["core", "crates/myapp-contract", ...]
core/                         # Existing pure domain (ensure `rlib` in crate-type)
crates/myapp-contract/        # New pactum crate depending on `core`
  src/lib.rs                  #   Wire Models, define_rule!, Endpoint operations, #[pactum::export] facades
```

Use this when `core/` already has complex `#[derive(uniffi::Object)]` types, existing Swift/Kotlin call sites you do not want to touch yet, or when you want strict separation between FFI-free domain logic and wire contracts.

### Option B — Standardize `core/` in-place

Add `pactum` directly to `core/` so wire models, normalization rules, `Endpoint` descriptors, and existing `#[uniffi::export]` objects live in one crate:

```text
Cargo.toml                    # [workspace] members = ["core", ...]
core/
  Cargo.toml                  # crate-type = ["cdylib", "staticlib", "rlib"], pactum = "0.7"
  src/lib.rs                  # #[cfg(feature = "uniffi")] pactum::setup_uniffi!() + Model + contract!
```

Existing `#[uniffi::export]`, `#[derive(uniffi::Object)]`, `uniffi::custom_type!`, record/enum methods, and explicit `cancel()` flags continue to work alongside `pactum`.

---

## Before / After Examples

### 1. `Cargo.toml` and `src/lib.rs` (Option B)

**Before (`rust-domain` `core/Cargo.toml`):**

```toml
[lib]
crate-type = ["cdylib", "staticlib"]

[dependencies]
uniffi = { version = "=0.32.1", features = ["cli"] }
thiserror = "2.0"
```

**After (feature-gated UniFFI, `rlib` added, `pactum` wired in):**

```toml
[lib]
crate-type = ["cdylib", "staticlib", "rlib"]

[features]
# Keep `default = ["uniffi"]` temporarily if your existing Xcode/Gradle scripts
# invoke cargo without `--features uniffi`, or pass `--features uniffi` explicitly.
default = []
uniffi = ["dep:uniffi"]

[dependencies]
async-trait = "0.1" # Only required if exporting async traits over uniffi =0.31.2
pactum = "0.7"
serde = { version = "1.0", features = ["derive"] }
# Use "=0.31.2" for `cargo pactum bindgen` / WASM2 / Go / C#, or keep "=0.32.1" for mobile-only (see below).
uniffi = { version = "=0.31.2", optional = true }
```

In `src/lib.rs`, replace `uniffi::setup_scaffolding!();` with `pactum::setup_uniffi!();` — **never call both**, because `pactum::setup_uniffi!()` invokes `::uniffi::setup_scaffolding!()` internally and defines `PactumBindError` (including `From<uniffi::UnexpectedUniFFICallbackError>`):

```rust
#[cfg(feature = "uniffi")]
pactum::setup_uniffi!();

// Existing `#[derive(uniffi::Object)]`, `uniffi::custom_type!`, and `cancel()` flags keep working:
#[cfg_attr(feature = "uniffi", derive(uniffi::Object))]
pub struct SyncJob { /* ... */ }
```

### 2. Ad-Hoc Validation -> `define_rule!`, `#[derive(Model)]`, `#[export]`, `contract!`

**Before:**

```rust
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum CoreError {
    #[error("invalid input: {reason}")]
    Invalid { reason: String },
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct CreateAccountInput {
    pub handle: String,
    pub email: String,
}

#[uniffi::export]
pub fn normalize_and_validate_account(input: CreateAccountInput) -> Result<CreateAccountInput, CoreError> {
    let handle = input.handle.trim().to_lowercase();
    if handle.len() < 2 || handle.len() > 32 {
        return Err(CoreError::Invalid { reason: "handle must be 2..32 chars".into() });
    }
    let email = input.email.trim().to_string();
    if !email.contains('@') {
        return Err(CoreError::Invalid { reason: "invalid email".into() });
    }
    Ok(CreateAccountInput { handle, email })
}
```

**After (`pactum`):**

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

/// Shared pure validation usable directly in Swift, Kotlin, Browser WASM2, and Node.js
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

Clients now receive structured `PactumBindError::Invalid { code, reason, issues }` with per-field wire keys (`handle`, `email`), while servers get `decode_create_account_body`, `Endpoint::CreateAccount`, JSON Schema, OpenAPI 3.1, and `cargo pactum diff` snapshots for free.

### 3. Eliminating `bindings/napi/` Mirror Structs

**Before (`node/addon/src/lib.rs` in `rust-domain`):**

```rust
#[napi(object)]
pub struct CreateAccountInput {
    pub handle: String,
    pub email: String,
}

impl From<CreateAccountInput> for core::CreateAccountInput {
    fn from(v: CreateAccountInput) -> Self { /* field-by-field */ }
}
// + From<core::...> for ... + manual round-trip tests per struct
```

**After (`pactum::setup_napi!()` — see [examples/peer-chat/bindings-node/src/lib.rs](../examples/peer-chat/bindings-node/src/lib.rs)):**

```rust
use napi::bindgen_prelude::*;
use napi_derive::napi;
use myapp_contract as contract;

pactum::setup_napi!();

#[napi]
pub fn decode_create_account_body(
    env: &Env,
    bytes: Uint8Array,
    wire_format: String,
) -> Result<Unknown<'_>> {
    let fmt = parse_napi_format(&wire_format)?;
    let value = contract::decode_create_account_body(bytes.as_ref(), fmt)
        .map_err(pactum_err_to_napi)?;
    let json = serde_json::to_value(&value).map_err(fail)?;
    json_to_napi(env, &json)
}
```

Or enable `napi` feature exports directly with `#[pactum::export]` to generate `*_napi` wrappers automatically without writing manual `#[napi(object)]` mirror structs.

---

## UniFFI Version Alignment (`=0.32.1` vs `=0.31.2`)

`rust-domain` pins `uniffi = "=0.32.1"`, whereas `cargo pactum bindgen` embeds `uniffi = "=0.31.2"` (required for Browser WASM2, Go, and C#). Choose **one** path explicitly:

| Choice | Best for | Rules to follow |
|---|---|---|
| **Path 1 — Align to `=0.31.2`** | Workspaces adding Browser WASM2 (`ubrn`), Python, Go, or C#, or wanting `cargo pactum bindgen` out of the box | Pin `uniffi = "=0.31.2"` across crate & bindgen (or use `cargo pactum bindgen` directly). `0.31.2` already includes the ARM32 JNA signedness and BOM fixes and avoids `0.32.0`'s aarch64 checksum bug. **Regenerate Swift and Kotlin bindings in the same commit** so runtime API checksums match. |
| **Path 2 — Stay on `=0.32.1`** | Mobile-only `rust-domain` apps (Swift + Kotlin + optional Node.js NAPI) with no WASM2/Go/C# | `pactum` does not depend on `uniffi` directly — its macros only emit `::uniffi::...` tokens. Keep your workspace `uniffi-bindgen` binary at `=0.32.1`, **never run `cargo pactum bindgen`** (it embeds `0.31.2` and will throw a runtime checksum mismatch), and keep any foreign callback traits on direct `#[uniffi::export(rust, foreign)]` rather than `#[pactum::export] pub trait` (which emits `with_foreign`). |

---

## What Stays Unchanged from `rust-domain`

Do **not** undo these mobile and server host invariants during standardization:

- **IDE project ownership:** Never create or edit `project.pbxproj`, `.xcodeproj`, `.xcworkspace`, `.xcscheme`, or `.idea/`. Keep human-created IDE targets and plain-text `Package.swift` / `*.gradle.kts` / Cargo edits.
- **Android NDK & JNA:** Keep `cargo-ndk`, `net.java.dev.jna:jna:...@aar`, and `attach_current_thread_permanently` for Rust-to-Kotlin callbacks.
- **Apple XCFramework:** Keep `staticlib` in `[lib].crate-type` and `uniffi-bindgen-swift` when using an in-workspace bindgen.
- **Cancellation:** UniFFI has no native cancellation propagation — keep explicit `cancel()` methods/flags.
- **Host IO & queues:** Keep Room/SwiftData/SQLite/Postgres in the host, keep BullMQ (`maxmemory-policy=noeviction`, idempotent job execution), and keep process-scoped APNs/FCM clients.

---

## Other Similar Existing Setups

- **Existing Rust `serde` DTO workspace (`axum` / `actix-web` + `ts-rs` / `typeshare`):** Derive `Model`, add `define_rule!`, `#[norm]`, `#[check]`, and `contract!` to your shared DTO crate to gain normalization, structured `422` `FieldIssue` errors, typed `Endpoint` routes, `contract_openapi_json()`, `cargo pactum diff`, and optional Browser WASM2 without touching your web framework handlers.
- **Existing `wasm-bindgen` shared logic crate:** Move or keep pure domain logic in an FFI-free `*-logic` crate, and wrap exported types/functions in `*-contract` with `#[pactum::export]` so the exact same Rust logic compiles to Browser WASM2 (`ubrn`), Swift, Kotlin, Python, Go, C#, and Node.js.

---

## Incremental Migration Checklist

1. **Verify purity first:** `cargo pactum check -p <your-core-crate>` (confirm zero DB/HTTP/runtime dependencies).
2. **Choose topology & UniFFI pin:** Option A (wrap alongside) vs Option B (in-place), and Path 1 (`=0.31.2`) vs Path 2 (`=0.32.1`).
3. **Wire `pactum`:** Add `rlib` to `crate-type`, add `pactum = "0.7"`, and switch `uniffi::setup_scaffolding!()` to `#[cfg(feature = "uniffi")] pactum::setup_uniffi!()` (if Option B).
4. **Migrate one boundary:** Convert one high-churn request/command DTO to `Model` + `define_rule!` + `Endpoint` + Rust round-trip test.
5. **Retire NAPI mirrors:** Replace `#[napi(object)]` mirror structs for migrated types with `pactum::setup_napi!()` / `*_napi` wrappers.
6. **Lock in CI:** Run `cargo test --workspace`, `cargo pactum check -p <crate>`, and `cargo pactum diff old.idl.json new.idl.json`.

See also [README.md](../README.md) for the full feature overview and CLI reference.
