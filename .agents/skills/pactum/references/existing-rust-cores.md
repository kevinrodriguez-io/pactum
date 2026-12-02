# Standardizing Existing Shared Rust Cores (including `rust-domain`)

Use this guide when migrating or standardizing an existing shared-Rust-core workspace onto `pactum` — especially repositories built with [`kevinrodriguez-io/rust-domain`](https://github.com/kevinrodriguez-io/rust-domain), hand-rolled UniFFI + NAPI-RS cores, `wasm-bindgen` shared logic crates, or `serde` DTO crates.

## 1. Detection checklist (run before editing anything)

Inspect the existing workspace before adding `pactum` or changing crate manifests:

1. **Crate names & workspace layout:** Check `Cargo.toml` for `core/`, `*-core`, `*-domain`, or `shared`. `cargo pactum check` auto-discovers `contract` / `*-contract` and `logic` / `*-logic`, so any other crate name requires `cargo pactum check -p <crate>` unless paired with a `*-contract` crate.
2. **`crate-type`:** Check `[lib]`. Adding `rlib` alongside `["cdylib", "staticlib"]` is required if another Rust crate (such as a new `*-contract` or NAPI adapter) depends on it; `staticlib` remains required for iOS linking.
3. **`uniffi` version & bindgen:** Inspect `Cargo.toml` and `Cargo.lock` for `uniffi` and whether an in-workspace `uniffi-bindgen/` `[[bin]]` exists (`rust-domain` pins `=0.32.1`; `cargo pactum bindgen` embeds `=0.31.2`).
4. **Scaffolding macro:** Search for `uniffi::setup_scaffolding!()` and `include_scaffolding!()`. `pactum::setup_uniffi!()` calls `::uniffi::setup_scaffolding!()` internally, so **never** call both in the same crate.
5. **NAPI-RS mirror layer:** Check `bindings/napi/` or `node/addon/` for hand-written `#[napi(object)]` mirror structs and `From` conversions.
6. **Core purity:** Verify zero DB, HTTP, or async-runtime crates (`sqlx`, `diesel`, `rusqlite`, `reqwest`, `tokio`, etc.) inside the core via `cargo pactum check -p <crate>`.
7. **IDE project files:** Detect `project.pbxproj`, `.xcodeproj`, `.xcworkspace`, `.xcscheme`, and `.idea/`. **Never create or hand-edit IDE-generated project files** — preserve `rust-domain`'s rule that the human owns Xcode and Android Studio UI targets while the agent edits only Rust, Gradle (`*.gradle.kts`), and `Package.swift` / build scripts.

---

## 2. Two adoption topologies (incremental, no big-bang rewrite)

Choose the topology that fits the existing repo:

### Option A — Wrap alongside (lowest risk for an existing `core/`)

Leave the existing `core/` crate untouched as pure domain logic (acting in the `*-logic` role, verified with `cargo pactum check -p <core>`), and add a `crates/<app>-contract` crate (`cargo pactum init <app>`):

- `core/` keeps its existing `#[uniffi::export]` objects, custom types, and `cargo test` suite. Ensure `[lib]` includes `rlib` if `core/` only declared `["cdylib", "staticlib"]`.
- `crates/<app>-contract` depends on `core/`, defines wire `Model`s, `define_rule!`, `Endpoint` routes, codecs, JSON Schema / OpenAPI 3.1, and `#[pactum::export]` wrappers delegating to `core/`.
- Migrate endpoints and DTOs incrementally from host-side manual validation into `crates/<app>-contract`.

### Option B — Standardize `core/` in-place

Adopt `pactum` directly inside the existing `core/` crate when you want one crate for both wire contracts and domain logic:

- Add `pactum = "0.7"` and `serde = { version = "1.0", features = ["derive"] }` to `core/Cargo.toml`.
- Ensure `[lib]` is `crate-type = ["cdylib", "staticlib", "rlib"]`.
- Replace `uniffi::setup_scaffolding!()` with `#[cfg(feature = "uniffi")] pactum::setup_uniffi!()` and gate `uniffi` behind `[features] uniffi = ["dep:uniffi"]` (optionally keep `default = ["uniffi"]` temporarily until existing iOS/Android build scripts pass `--features uniffi`).
- Keep existing `#[uniffi::export]`, `#[derive(uniffi::Object)]`, `uniffi::custom_type!`, record/enum methods, and explicit `cancel()` flags working side-by-side while migrating wire payloads and pure functions to `Model`, `define_rule!`, `#[pactum::export]`, and `contract!`.

---

## 3. UniFFI version alignment (`=0.32.1` vs `=0.31.2`) — CRITICAL

Pick **one** UniFFI alignment path explicitly based on your target platforms:

| Path | When to choose | Required rules |
|---|---|---|
| **Path 1 — Align to `=0.31.2`** | You want `cargo pactum bindgen`, Browser WASM2 (`ubrn`), Go, C#, or Python bindings | Pin `uniffi = "=0.31.2"` across crate & bindgen (or retire the custom `uniffi-bindgen/` binary in favor of `cargo pactum bindgen`, which embeds `=0.31.2`). `0.31.2` already includes the ARM32 JNA signedness and BOM fixes and avoids `0.32.0`'s aarch64 checksum bug. **Regenerate Swift and Kotlin bindings in the same commit** to prevent runtime `UniFFI API checksum mismatch`. |
| **Path 2 — Keep `=0.32.1`** | Mobile-only `rust-domain` workspace (Swift + Kotlin, plus optional Node NAPI) with no WASM2/Go/C# | `pactum` does not depend on `uniffi` directly — its macros only emit `::uniffi::...` tokens. You may keep your workspace `uniffi-bindgen` pinned at `=0.32.1` under two strict rules: **(1) Never run `cargo pactum bindgen`** (it embeds `0.31.2` and will cause a runtime `UniFFI API checksum mismatch` — keep invoking `cargo run -p uniffi-bindgen` / `uniffi-bindgen-swift`), and **(2) keep foreign callback traits on direct `#[uniffi::export(rust, foreign)]`** (because `#[pactum::export] pub trait` emits `#[::uniffi::export(with_foreign)]`, which is deprecated in 0.32). |

---

## 4. `rust-domain` -> `pactum` standardization map

| `rust-domain` pattern | `pactum` standard | Notes & advantages |
|---|---|---|
| `core/` pure domain | `*-logic` or `core/` checked with `cargo pactum check -p <crate>` | Preserves zero-IO domain tested via `cargo test` |
| `uniffi::setup_scaffolding!()` + manual `From<UnexpectedUniFFICallbackError>` | `#[cfg(feature = "uniffi")] pactum::setup_uniffi!()` | Calls `::uniffi::setup_scaffolding!()`, wires wasm2 runtime, and implements `From<UnexpectedUniFFICallbackError>` for `PactumBindError` automatically |
| Manual field checks + flat `CoreError::Invalid { reason }` | `#[derive(Model)]`, `define_rule!`, `#[norm]`, `#[check]`, `#[constraint]` | Emits structured `Error::Invalid { code, reason, issues }` (`PactumBindError::Invalid` + `Vec<PactumIssue>`), plus JSON Schema, OpenAPI 3.1, and `cargo pactum diff` |
| `bindings/napi/` / `node/addon/` `#[napi(object)]` mirrors + `From` impls + mirror round-trip tests | `pactum::setup_napi!()` (`json_to_napi`/`napi_to_json` + `decode_*`/`encode_*`) or `#[pactum::export]` `*_napi` wrappers | Eliminates hand-maintained NAPI mirror structs and silent field drift |
| Host DB / BullMQ / APNs / FCM inversion | Stays in the host; use `#[pactum::export] pub trait` + `scope(server, resolver = ..., feature = "server")` only for async validation/policy lookups | Bridges Node via `call_async_catch` (catching sync throws and rejected Promises into `Error::Host`, never `napi_fatal_exception`) and UniFFI via `From<UnexpectedUniFFICallbackError>` |
| Manual `cargo tree \| grep ...` purity check | `cargo pactum check [-p <crate>]` | Checks default + non-NAPI feature dep trees for banned IO crates and AST-inspects `.rs` files (`#[cfg(test)]`, comments, strings, and unrelated domain names are ignored) |

### What NOT to change from `rust-domain`

Keep these hard-won mobile and host practices intact:
- **IDE ownership:** Never touch `project.pbxproj`, `.xcodeproj`, `.xcworkspace`, `.xcscheme`, or `.idea/`.
- **Android build & threading:** Keep `cargo-ndk`, `net.java.dev.jna:jna:...@aar`, and `attach_current_thread_permanently` for any Rust-to-Kotlin callbacks.
- **Apple build:** Keep `staticlib` in `crate-type`, XCFramework linking, and `uniffi-bindgen-swift` when using an in-workspace bindgen.
- **Cancellation:** UniFFI still has no native cancellation propagation — keep explicit `cancel()` methods/flags mapped to an error variant.
- **Host-owned IO & queues:** Keep Room/SwiftData/SQLite/Postgres, BullMQ (`maxmemory-policy=noeviction`, idempotent job execution), and process-scoped APNs/FCM connection pools in the hosts.

---

## 5. Other similar existing setups

- **Existing `serde` DTO crate (Axum/Actix + `ts-rs` / `typeshare` / manual TS types):** Add `pactum` (`#[derive(Model)]`, `define_rule!`, `#[norm]`, `#[check]`, `contract!`) to the DTO crate to gain normalization, structured `422` `FieldIssue` errors, typed `Endpoint` routes, OpenAPI 3.1 (`contract_openapi_json()`), `cargo pactum diff`, and optional Browser WASM2 bindings without changing the Rust HTTP server.
- **Existing `wasm-bindgen` shared logic crate:** Keep pure domain code in `*-logic` (FFI-free) and expose it via `#[pactum::export]` in `*-contract` with `WASM2` (`ubrn`) when the same rules must also run on iOS, Android, Python, Go, C#, or Node.js.

---

## 6. Recommended standardization order & verification gates

1. Run `cargo pactum check -p <core>` (or inspect `cargo tree -p <core>`) to confirm zero IO crates.
2. Choose Option A (wrap alongside) vs Option B (in-place) and Path 1 (`=0.31.2`) vs Path 2 (`=0.32.1`).
3. Wire `pactum` into `Cargo.toml` and `#[cfg(feature = "uniffi")] pactum::setup_uniffi!()` (ensuring `uniffi::setup_scaffolding!()` is removed if Option B).
4. Migrate one wire boundary first (`Model` + `define_rule!` + `Endpoint` + Rust round-trip test).
5. Retire NAPI `#[napi(object)]` mirror structs for migrated types in favor of `pactum::setup_napi!()` / `#[pactum::export]` `*_napi` functions.
6. Verify before finishing:
   - `cargo test --workspace` passes (including Rust round-trip and domain tests).
   - `cargo pactum check [-p <core>]` passes.
   - `cargo pactum diff old.idl.json new.idl.json` runs in CI once `contract_idl_json()` is exported.
   - Regenerated mobile/Node/WASM bindings compile and pass host smoke checks.
