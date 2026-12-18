---
title: Migrating Existing Rust Cores
description: Incrementally standardize rust-domain, hand-rolled UniFFI/NAPI-RS, wasm-bindgen, or serde DTO crates onto pactum without a rewrite.
section: Hosts & Clients
order: 13
keywords:
  - migrate rust-domain to pactum
  - eliminate napi-rs mirror structs
  - standardize hand-rolled uniffi rust crate
  - wasm-bindgen to uniffi wasm2 pactum
  - uniffi 0.31.2 setup_uniffi migration
---

If you already share a zero-IO Rust core across mobile or Node.js (such as a [`kevinrodriguez-io/rust-domain`](https://github.com/kevinrodriguez-io/rust-domain) `core/` workspace, a hand-rolled UniFFI/NAPI-RS setup, `wasm-bindgen`, or a `serde` DTO crate), you do **not** need a rewrite to adopt `pactum`.

## Side-by-Side: `rust-domain` vs `pactum`

| Concern | `rust-domain` baseline | `pactum` standard |
|---|---|---|
| **Crate role** | `core/` (`cdylib` + `staticlib`) | ✅ `*-logic` (FFI-free pure logic) + `*-contract` (`cdylib` + `staticlib` + `rlib`), or combined `*-contract` |
| **UniFFI scaffolding** | ⚠️ `uniffi::setup_scaffolding!()` + manual `From<UnexpectedUniFFICallbackError>` | ✅ `#[cfg(feature = "uniffi")] pactum::setup_uniffi!()` (zero `thiserror` needed) |
| **Validation & errors** | ⚠️ Manual checks returning `CoreError::Invalid { reason }` | ✅ `define_rule!`, `#[norm]`, `#[check]`, `#[constraint]` -> structured `Error::Invalid { code, reason, issues }` |
| **Node.js NAPI layer** | ⚠️ `bindings/napi/` with `#[napi(object)]` mirror structs + `From` impls | ✅ `pactum::setup_napi!()` + `#[pactum::export]` `*_napi` wrappers (zero mirror structs) |
| **Purity enforcement** | ⚠️ Manual `cargo tree \| grep` | ✅ `cargo pactum check [-p <crate>]` (dependency trees + `syn` AST inspection) |
| **Schemas, routes & diffs** | ❌ Manual / none | ✅ `contract_openapi_json()`, `contract_json_schema()`, `Endpoint` / `route_of`, `cargo pactum diff` |
| **Targets** | ⚠️ Swift, Kotlin, optional Node.js | ✅ Rust, Swift, Kotlin, Node.js, Browser WASM2, Python, Go, C#, OpenAPI 3.1 |

## Choosing Your Adoption Topology

### Option A: Wrap `core/` alongside a new `*-contract` crate (lowest risk)

Keep your existing `core/` crate untouched in the `*-logic` role (ensure `rlib` is in `crate-type`), and add `crates/<app>-contract` (`cargo pactum init <app>`) in front of it:

```text
Cargo.toml                    # [workspace] members = ["core", "crates/myapp-contract", ...]
core/                         # Existing pure domain (ensure `rlib` in crate-type)
crates/myapp-contract/        # New pactum crate depending on `core`
  src/lib.rs                  #   Wire Models, define_rule!, Endpoint operations, #[pactum::export] facades
```

Use this when `core/` already has complex `#[derive(uniffi::Object)]` types or existing Swift/Kotlin call sites you do not want to touch yet.

### Option B: Standardize `core/` in-place

Add `pactum = "0.7"` directly to `core/` so wire models, normalization rules, `Endpoint` descriptors, and existing `#[uniffi::export]` objects live in one crate:

```toml
[lib]
crate-type = ["cdylib", "staticlib", "rlib"]

[features]
default = []
uniffi = ["dep:uniffi"]

[dependencies]
pactum = "0.7"
serde = { version = "1.0", features = ["derive"] }
# Use "=0.31.2" for `cargo pactum bindgen` / WASM2 / Go / C#
uniffi = { version = "=0.31.2", optional = true }
```

In `src/lib.rs`, replace `uniffi::setup_scaffolding!();` with `pactum::setup_uniffi!();`. **Never call both**, because `pactum::setup_uniffi!()` invokes `::uniffi::setup_scaffolding!()` internally and defines `PactumBindError`:

```rust
#[cfg(feature = "uniffi")]
pactum::setup_uniffi!();

// Existing `#[derive(uniffi::Object)]` and `uniffi::custom_type!` continue working:
#[cfg_attr(feature = "uniffi", derive(uniffi::Object))]
pub struct SyncJob { /* ... */ }
```

## Enforcing Purity on Any Existing Crate Name

Even if your shared crate is named `core` rather than `*-contract` or `*-logic`, you can lint it directly with:

```bash
cargo pactum check -p core
```

Or declare it permanently in `pactum.toml` under `[check] crates = ["core"]`.
