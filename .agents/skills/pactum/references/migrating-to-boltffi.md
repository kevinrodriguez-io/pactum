# Migrating from UniFFI / NAPI-RS / `ubrn` / Go to BoltFFI (`0.33.2`)

For a full step-by-step agent playbook, install or load the dedicated `pactum-migrate-boltffi` skill (`npx skills add kevinrodriguez-io/pactum --skill pactum-migrate-boltffi` or `cargo pactum skill --migration`).

## Summary of breaking changes for FFI targets

Pure-Rust contracts, `pactum-axum`, OpenAPI 3.1, and zero-WASM `pactum-client` need **zero changes**. For polyglot FFI targets:

1. **Cargo & Rust contract crate:**
   - Replace `uniffi = "=0.31.2"`, `uniffi-runtime-wasm`, `napi`, `napi-derive`, and `napi-build` with `boltffi = { version = "=0.33.2", optional = true }` and feature `boltffi = ["dep:boltffi"]`.
   - Replace `pactum::setup_uniffi!()` / `pactum::setup_napi!()` with `#[cfg(feature = "boltffi")] pactum::setup_boltffi!()`.
   - Add `Copy` to primitive-only `#[export]` structs (e.g. `OkView { pub ok: bool }`, `MessageAck { pub message_id: i64 }`).
   - Replace `#[cfg_attr(feature = "uniffi", ::uniffi::export)]` with `#[cfg_attr(feature = "boltffi", ::boltffi::export)]`.
   - Delete `uniffi-bindgen/`, `bindings-node/`, `ubrn.config.yaml`, and `uniffi.toml`.
2. **Tooling & `pactum.toml`:**
   - Install `boltffi_cli` `0.33.2` (`cargo install boltffi_cli --version 0.33.2`) and pin `"@boltffi/runtime": "0.33.2"` (+ `typescript` & `@types/node`) in JS/TS `package.json`.
   - Remove `lang = "napi"`, `lang = "go"`, and `no-format` / `no_format` from `pactum.toml`; use `lang = "wasm"` for both Browser and Node.js.
   - Regenerate with `cargo pactum bindgen --all`.
3. **Target call sites:**
   - **Browser WASM:** `import init from "./generated/<crate>"`; `fetch(new URL("./generated/<crate>_bg.wasm", import.meta.url)).then(init)`; pass `Uint8Array` (not `ArrayBuffer`) and `null` (not `undefined`); catch `PactumBindErrorException` (`err.value.tag`).
   - **Node.js:** Delete `bindings-node/`; import `../generated/<crate>_node.js` and `await contract.initialized`; use `HostFormat.Json`/`Binary`, `{ tag: "VariantName", ... }`, and `PactumBindErrorException`.
   - **Python:** Install `generated/wheelhouse/<crate>-*.whl`; remove `sys.path.insert`; catch `PactumBindErrorException` (`isinstance(exc.error, contract.PactumBindErrorInvalid)`); callback trait methods are sync returning `(True, val)` / `(False, err)`.
   - **Kotlin / Android:** Remove JNA from Gradle; change `uniffi.<crate>` -> `pactum.<crate>` and `PactumBindException` -> `PactumBindError`; pass `--lib-out app/src/main/jniLibs` on `--lang kotlin` so `boltffi pack android` compiles `jni/jni_glue.c` and links `lib<crate>.so`.
   - **Swift:** Bridging header `#include "Generated/boltffi.h"`; lowerCamelCase enum cases (`.invalid`, `.host`, `.codec`, `.frameTooLarge`).
   - **C#:** `using Pactum.<PascalCrate>;`, `<PascalCrate>.Method(...)`, `catch (PactumBindErrorException ex) when (ex.Error is PactumBindError.Invalid invalid)` (`invalid.Code`, `invalid.Reason`).
   - **Go:** Removed; consume static OpenAPI 3.1 (`cargo pactum openapi`) or migrate thin hosts to Node.js WASM.
4. **Verify:** `cargo test --workspace && cargo pactum check && cargo pactum doctor && cargo pactum diff --against <prev-ref>`.
