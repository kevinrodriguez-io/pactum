---
title: Migrating Existing Rust Cores
description: Incrementally standardize rust-domain, hand-rolled FFI, wasm-bindgen, or serde DTO crates onto pactum and BoltFFI without a rewrite.
section: Hosts & Clients
order: 13
keywords:
  - migrate rust-domain to pactum
  - unify browser and nodejs wasm boltffi
  - standardize hand-rolled ffi rust crate
  - wasm-bindgen to boltffi pactum
  - boltffi 0.33.2 setup_boltffi migration
---

If you already share a zero-IO Rust core across mobile or Node.js (such as a [`kevinrodriguez-io/rust-domain`](https://github.com/kevinrodriguez-io/rust-domain) `core/` workspace, a hand-rolled FFI setup, `wasm-bindgen`, or a `serde` DTO crate), you do **not** need a rewrite to adopt `pactum`.

## Side-by-Side: `rust-domain` vs `pactum`

| Concern | `rust-domain` baseline | `pactum` standard |
|---|---|---|
| **Crate role** | `core/` (`cdylib` + `staticlib`) | ✅ `*-logic` (FFI-free pure logic) + `*-contract` (`cdylib` + `staticlib` + `rlib`), or combined `*-contract` |
| **BoltFFI scaffolding** | ⚠️ Manual scaffolding + callback error wiring | ✅ `#[cfg(feature = "boltffi")] pactum::setup_boltffi!()` (zero `thiserror` needed) |
| **Validation & errors** | ⚠️ Manual checks returning `CoreError::Invalid { reason }` | ✅ `define_rule!`, `#[norm]`, `#[check]`, `#[constraint]` -> structured `Error::Invalid { code, reason, issues }` |
| **Browser & Node.js layer** | ⚠️ Separate browser glue + Node native addon mirror structs | ✅ Single BoltFFI WASM/TypeScript package (`bundler.js`, `web.js`, `node.js`) with zero mirror structs |
| **Purity enforcement** | ⚠️ Manual `cargo tree \| grep` | ✅ `cargo pactum check [-p <crate>]` (dependency trees + `syn` AST inspection) |
| **Schemas, routes & diffs** | ❌ Manual / none | ✅ `contract_openapi_json()`, `contract_json_schema()`, `Endpoint` / `route_of`, `cargo pactum diff` |
| **Targets** | ⚠️ Swift, Kotlin, optional Node.js | ✅ Rust, Swift, Kotlin, Java, C#, Python, Browser & Node.js WASM, OpenAPI 3.1 |

## Choosing Your Adoption Topology

### Option A: Wrap `core/` alongside a new `*-contract` crate (lowest risk)

Keep your existing `core/` crate untouched in the `*-logic` role (ensure `rlib` is in `crate-type`), and add `crates/<app>-contract` (`cargo pactum init <app>`) in front of it:

```text
Cargo.toml                    # [workspace] members = ["core", "crates/myapp-contract", ...]
core/                         # Existing pure domain (ensure `rlib` in crate-type)
crates/myapp-contract/        # New pactum crate depending on `core`
  src/lib.rs                  #   Wire Models, define_rule!, Endpoint operations, #[pactum::export] facades
```

Use this when `core/` already has existing Swift/Kotlin call sites you do not want to touch yet.

### Option B: Standardize `core/` in-place

Add `pactum = "0.8"` directly to `core/` so wire models, normalization rules, `Endpoint` descriptors, and existing `#[boltffi::export]` items live in one crate:

```toml
[lib]
crate-type = ["cdylib", "staticlib", "rlib"]

[features]
default = []
boltffi = ["dep:boltffi"]

[dependencies]
pactum = "0.8"
serde = { version = "1.0", features = ["derive"] }
boltffi = { version = "=0.33.2", optional = true }
```

In `src/lib.rs`, replace `boltffi::scaffolding!();` with `pactum::setup_boltffi!();`. **Never call both**, because `pactum::setup_boltffi!()` invokes `::boltffi::scaffolding!()` internally and defines `PactumBindError`:

```rust
#[cfg(feature = "boltffi")]
pactum::setup_boltffi!();
```

## Enforcing Purity on Any Existing Crate Name

Even if your shared crate is named `core` rather than `*-contract` or `*-logic`, you can lint it directly with:

```bash
cargo pactum check -p core
```

Or declare it permanently in `pactum.toml` under `[check] crates = ["core"]`.
