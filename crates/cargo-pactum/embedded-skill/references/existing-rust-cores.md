# Standardizing Existing Shared Rust Cores (including `rust-domain`)

Use this guide when migrating or standardizing an existing shared-Rust-core workspace onto `pactum`, especially repositories built with [`kevinrodriguez-io/rust-domain`](https://github.com/kevinrodriguez-io/rust-domain), hand-rolled FFI cores, `wasm-bindgen` shared logic crates, or `serde` DTO crates.

## 1. Detection checklist (run before editing anything)

Inspect the existing workspace before adding `pactum` or changing crate manifests:

1. **Crate names & workspace layout:** Check `Cargo.toml` for `core/`, `*-core`, `*-domain`, or `shared`. `cargo pactum check` auto-discovers `contract` / `*-contract` and `logic` / `*-logic`, so any other crate name requires `cargo pactum check -p <crate>` unless paired with a `*-contract` crate.
2. **`crate-type`:** Check `[lib]`. Adding `rlib` alongside `["cdylib", "staticlib"]` is required if another Rust crate (such as a new `*-contract`) depends on it; `staticlib` remains required for iOS linking.
3. **FFI pin & bindgen:** Check `Cargo.toml` and `Cargo.lock` for `boltffi = "=0.33.2"` (or legacy FFI crates being replaced) and verify `boltffi --version` matches `0.33.2` via `cargo pactum doctor`.
4. **Scaffolding macro:** Search for `boltffi::scaffolding!()`. `pactum::setup_boltffi!()` calls `::boltffi::scaffolding!()` internally, so **never** call both in the same crate.
5. **Separate JS/Node addon crates:** Check `bindings/napi/` or `node/addon/` for hand-written mirror structs that can be retired once BoltFFI's unified WASM/TypeScript package (`bundler.js`, `web.js`, `node.js`) covers both Browser and Node.js.
6. **Core purity:** Verify zero DB, HTTP, or async-runtime crates (`sqlx`, `diesel`, `rusqlite`, `reqwest`, `tokio`, etc.) inside the core via `cargo pactum check -p <crate>`.
7. **IDE project files:** Detect `project.pbxproj`, `.xcodeproj`, `.xcworkspace`, `.xcscheme`, and `.idea/`. **Never create or hand-edit IDE-generated project files**: preserve the rule that the human owns Xcode and Android Studio UI targets while the agent edits only Rust, Gradle (`*.gradle.kts`), and `Package.swift` / build scripts.

---

## 2. Two adoption topologies (incremental, no big-bang rewrite)

Choose the topology that fits the existing repo:

### Option A: Wrap alongside (lowest risk for an existing `core/`)

Leave the existing `core/` crate untouched as pure domain logic (acting in the `*-logic` role, verified with `cargo pactum check -p <core>`), and add a `crates/<app>-contract` crate (`cargo pactum init <app>`):

- `core/` keeps its existing `cargo test` suite. Ensure `[lib]` includes `rlib` if `core/` only declared `["cdylib", "staticlib"]`.
- `crates/<app>-contract` depends on `core/`, defines wire `Model`s, `define_rule!`, `Endpoint` routes, codecs, JSON Schema / OpenAPI 3.1, and `#[pactum::export]` wrappers delegating to `core/`.
- Migrate endpoints and DTOs incrementally from host-side manual validation into `crates/<app>-contract`.

### Option B: Standardize `core/` in-place

Adopt `pactum` directly inside the existing `core/` crate when you want one crate for both wire contracts and domain logic:

- Add `pactum = "0.7"`, `serde = { version = "1.0", features = ["derive"] }`, and `boltffi = { version = "=0.33.2", optional = true }` to `core/Cargo.toml`.
- Ensure `[lib]` is `crate-type = ["cdylib", "staticlib", "rlib"]`.
- Replace `boltffi::scaffolding!()` with `#[cfg(feature = "boltffi")] pactum::setup_boltffi!()` and gate `boltffi` behind `[features] boltffi = ["dep:boltffi"]`.
- Keep existing `#[boltffi::export]`, `#[boltffi::data]`, and `boltffi::custom_type!` items working side-by-side while migrating wire payloads and pure functions to `Model`, `define_rule!`, `#[pactum::export]`, and `contract!`.

---

## 3. `rust-domain` -> `pactum` standardization map

| `rust-domain` pattern | `pactum` standard | Notes & advantages |
|---|---|---|
| `core/` pure domain | `*-logic` or `core/` checked with `cargo pactum check -p <crate>` | Preserves zero-IO domain tested via `cargo test` |
| Manual FFI scaffolding + callback error conversion | `#[cfg(feature = "boltffi")] pactum::setup_boltffi!()` | Calls `::boltffi::scaffolding!()` and registers `PactumBindError` + `From<UnexpectedFfiCallbackError>` automatically |
| Manual field checks + flat `CoreError::Invalid { reason }` | `#[derive(Model)]`, `define_rule!`, `#[norm]`, `#[check]`, `#[constraint]` | Emits structured `Error::Invalid { code, reason, issues }` (`PactumBindError::Invalid` + `Vec<PactumIssue>`), plus JSON Schema, OpenAPI 3.1, and `cargo pactum diff` |
| Separate Node addon mirror structs + browser WASM glue | Single BoltFFI WASM/TS package (`cargo pactum bindgen --lang wasm`) | Eliminates hand-maintained mirror structs and serves Browser (`bundler.js`/`web.js`) + Node.js (`node.js`) from one surface |
| Host DB / BullMQ / APNs / FCM inversion | Stays in the host; use `#[pactum::export] pub trait` + `scope(server, resolver = ..., feature = "server")` only for async validation/policy lookups | Host implements callback traits natively while contract crates remain IO-free |
| Manual `cargo tree \| grep ...` purity check | `cargo pactum check [-p <crate>]` | Checks default + optional feature dep trees for banned IO crates and AST-inspects `.rs` files (`#[cfg(test)]`, comments, strings, and unrelated domain names are ignored) |

### What NOT to change from `rust-domain`

Keep these hard-won mobile and host practices intact:
- **IDE ownership:** Never touch `project.pbxproj`, `.xcodeproj`, `.xcworkspace`, `.xcscheme`, or `.idea/`.
- **Android build:** Use `cargo pactum bindgen --lang kotlin --out ... --lib-out .../jniLibs` (or `boltffi pack android`) with `ANDROID_NDK_HOME` set so `jni/jni_glue.c` is compiled and linked with the Rust `staticlib` into `jniLibs/<abi>/lib<crate>.so` (no JNA dependency needed — BoltFFI uses direct JNI).
- **Apple build:** Keep `staticlib` in `crate-type` and XCFramework linking (`boltffi pack apple` or `cargo pactum bindgen --lang swift`).
- **Host-owned IO & queues:** Keep Room/SwiftData/SQLite/Postgres, BullMQ (`maxmemory-policy=noeviction`, idempotent job execution), and process-scoped APNs/FCM connection pools in the hosts.

---

## 4. Other similar existing setups

- **Existing `serde` DTO crate (Axum/Actix + `ts-rs` / `typeshare` / manual TS types):** Add `pactum` (`#[derive(Model)]`, `define_rule!`, `#[norm]`, `#[check]`, `contract!`) to the DTO crate to gain normalization, structured `422` `FieldIssue` errors, typed `Endpoint` routes, OpenAPI 3.1 (`contract_openapi_json()`), `cargo pactum diff`, and optional BoltFFI bindings without changing the Rust HTTP server.
- **Existing `wasm-bindgen` shared logic crate:** Keep pure domain code in `*-logic` (FFI-free) and expose it via `#[pactum::export]` in `*-contract` with BoltFFI when the same rules must also run on iOS, Android, Java, Python, C#, or Node.js.

---

## 5. Recommended standardization order & verification gates

1. Run `cargo pactum check -p <core>` (or inspect `cargo tree -p <core>`) to confirm zero IO crates.
2. Choose Option A (wrap alongside) vs Option B (in-place).
3. Wire `pactum` and `boltffi = { version = "=0.33.2", optional = true }` into `Cargo.toml` and `#[cfg(feature = "boltffi")] pactum::setup_boltffi!()`.
4. Migrate one wire boundary first (`Model` + `define_rule!` + `Endpoint` + Rust round-trip test).
5. Consolidate Browser + Node.js onto one BoltFFI WASM/TypeScript package (`cargo pactum bindgen --lang wasm`).
6. Verify before finishing:
   - `cargo test --workspace` passes (including Rust round-trip and domain tests).
   - `cargo pactum check [-p <core>]` passes.
   - `cargo pactum diff old.idl.json new.idl.json` runs in CI once `contract_idl_json()` is exported.
   - Regenerated bindings compile and pass host smoke checks.
