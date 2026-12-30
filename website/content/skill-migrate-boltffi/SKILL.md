---
name: pactum-migrate-boltffi
description: Migrate an existing pactum repository from UniFFI, NAPI-RS, ubrn (wasm2), uniffi-bindgen-cs, or Go bindings to BoltFFI 0.33.2. Use when upgrading contract crates, pactum.toml, and Swift, Kotlin/Android, Java, C#, Python, Browser WASM, or Node.js hosts and clients to pactum's unified BoltFFI toolchain.
license: Apache-2.0
compatibility: Requires Rust 1.90+, cargo, cargo-pactum, and boltffi_cli 0.33.2 (`boltffi`). Optional target toolchains include wasm32-unknown-unknown + Node.js 18+ (Browser/Node WASM), Python 3.10+ (wheel builds), Android NDK, Xcode, JDK, or .NET 8+.
metadata:
  version: "0.8.0"
  target-boltffi: "0.33.2"
  verified-on: "2026-12-29"
---

# Migrate a `pactum` repository to BoltFFI (`0.33.2`)

Execute this workflow when upgrading an existing `pactum` codebase from **UniFFI (`0.31.2`) + NAPI-RS + `ubrn` (`wasm2`) + `uniffi-bindgen-cs` + `uniffi-bindgen-go`** to the unified **BoltFFI `0.33.2`** toolchain.

Pure-Rust contracts, `pactum-axum` servers, OpenAPI 3.1 consumers, and zero-WASM `pactum-client` frontends require **no breaking changes** — skip FFI steps if the repo has no foreign bindings.

## Non-negotiable guardrails

1. **Preserve contract purity.** Never add IO, DB, or async-runtime crates to `*-contract` or `*-logic`. Verify with `cargo pactum check`.
2. **Preserve wire compatibility.** Do not change wire field names, `#[serde(...)]` tags, routes, or validation rules during the FFI swap. Confirm with `cargo pactum diff --against <prev-ref>`.
3. **Respect IDE project ownership.** Avoid rewriting human-owned `.xcodeproj/project.pbxproj`, `.xcworkspace`, or `.idea/` files unless updating an explicit Swift source filename or header reference.
4. **Pin BoltFFI versions identically everywhere:** `boltffi = "=0.33.2"` in `Cargo.toml`, `boltffi_cli` `0.33.2` on PATH, and `"@boltffi/runtime": "0.33.2"` in every JS/TS host `package.json`.

---

## Phase 0: Inventory the repository

Scan before editing so nothing legacy is left behind:

```bash
git grep -n -E 'setup_uniffi|setup_napi|uniffi|napi[-_]|"napi"|napi[[:space:]]*=|ubrn|uniffiInitAsync|PactumBindException|bindings-node|no[-_]format'
```

Verify required CLIs are installed:

```bash
boltffi --version       # must report 0.33.2 (install: cargo install boltffi_cli --version 0.33.2)
cargo pactum --version
rustup target list --installed | grep wasm32-unknown-unknown   # needed for Browser/Node WASM
```

If any contract crate has an existing git ref (e.g. `main`), keep it in mind for Phase 5's `cargo pactum diff --against <ref>`.

---

## Phase 1: Migrate Rust contract crates & workspace

### 1. Update `Cargo.toml` (workspace + every `*-contract` crate)

- Replace `uniffi = "=0.31.2"`, `uniffi-runtime-wasm`, `napi`, `napi-derive`, and `napi-build` with:
  ```toml
  [lib]
  crate-type = ["cdylib", "staticlib", "rlib"]

  [features]
  default = []
  boltffi = ["dep:boltffi"]

  [dependencies]
  boltffi = { version = "=0.33.2", optional = true }
  pactum = "0.8"
  serde = { version = "1.0", features = ["derive"] }
  ```
- Delete `[target.'cfg(target_arch = "wasm32")'.dependencies]` blocks that existed only for `uniffi-runtime-wasm` / `wasm-unstable-single-threaded`.
- Remove obsolete crates/files from `[workspace].members` / `exclude` and delete them from disk:
  - `uniffi-bindgen/`
  - `bindings-node/` (NAPI-RS wrapper crate)
  - `ubrn.config.yaml` and `uniffi.toml`

### 2. Update Rust contract sources

- Replace scaffolding macros:
  - `#[cfg(feature = "uniffi")] pactum::setup_uniffi!();` -> `#[cfg(feature = "boltffi")] pactum::setup_boltffi!();`
  - Delete `#[cfg(feature = "napi")] pactum::setup_napi!();` and any `#[cfg(feature = "napi")]` blocks or `napi` args on `#[pactum::export(...)]`.
- Replace `#[cfg_attr(feature = "uniffi", ::uniffi::export)]` with `#[cfg_attr(feature = "boltffi", ::boltffi::export)]` (or `#[pactum::export]`).
- **Add `Copy` to every primitive-only `#[export]` struct** (structs containing only `bool`, integers, or floats, e.g. `OkView { pub ok: bool }`, `MessageAck { pub message_id: i64 }`). BoltFFI lowers primitive-only structs to zero-copy direct structs requiring `Copy`.
- `#[pactum::async_trait]` is now uniformly `Send` across native and `wasm32`.

Verify Rust builds before touching foreign hosts:

```bash
cargo test --workspace
cargo test -p <contract-crate> --features boltffi
```

---

## Phase 2: Update `pactum.toml`, JS dependencies, and regenerate bindings

### 1. Update `pactum.toml`

- Delete `[[target]]` entries with `lang = "napi"` or `lang = "go"`.
- Replace Node NAPI targets with `lang = "wasm"` (or reuse an existing frontend's WASM output directory — one `boltffi pack wasm` output serves both Browser and Node.js).
- Remove `no-format` / `no_format` keys from all `[[target]]` entries.
- If using custom `--config`, ensure it points to `boltffi.toml` (or an overlay file alongside `boltffi.toml`, passed via `--overlay`).

### 2. Update JS / TS `package.json` (Browser & Node.js)

Remove `uniffi-bindgen-react-native` and NAPI packages; add:

```json
{
  "dependencies": {
    "@boltffi/runtime": "0.33.2"
  },
  "devDependencies": {
    "@types/node": "^24.10.1",
    "typescript": "^5.9.0"
  }
}
```

Run `npm install` (or equivalent package manager) so `node_modules/.bin/tsc` and `@boltffi/runtime` exist before running `boltffi pack wasm`.

### 3. Regenerate bindings

```bash
# All targets in pactum.toml
cargo pactum bindgen --all

# Or individual targets:
cargo pactum bindgen --lang wasm --crate <pkg> --out <dir> --release
cargo pactum bindgen --lang python --crate <pkg> --out <dir> [--python <venv-python>]
cargo pactum bindgen --lang kotlin --crate <pkg> --out <java-dir> [--lib-out <jniLibs-dir>]
cargo pactum bindgen --lang swift --crate <pkg> --out <dir>
cargo pactum bindgen --lang cs --crate <pkg> --out <cs-dir> --lib-out <native-dir>
cargo pactum bindgen --lang java --crate <pkg> --out <dir>
```

Delete stale generated UniFFI files (`uniffi/` package directories, `<crate>FFI.h`, `<crate>FFI.modulemap`, old `.wasm` without `_bg.wasm`, old `.py`/`.cs` UniFFI outputs).

---

## Phase 3: Update host & client call sites by target

### Browser / React (WASM)

| Before (UniFFI / `ubrn`) | After (BoltFFI `0.33.2`) |
|---|---|
| `import { uniffiInitAsync } from "./generated"` | `import init from "./generated/<crate>"` |
| `uniffiInitAsync(new URL("./generated/<crate>.wasm", import.meta.url))` | `fetch(new URL("./generated/<crate>_bg.wasm", import.meta.url)).then((r) => init(r))` |
| `decodeXHost(await res.arrayBuffer(), HostFormat.Json)` | `decodeXHost(new Uint8Array(await res.arrayBuffer()), HostFormat.Json)` |
| `validateDraft(a, b, opt \|\| undefined)` | `validateDraft(a, b, opt \|\| null)` |
| `PactumBindError.Invalid.instanceOf(err)` (`err.inner.code`) | `err instanceof PactumBindErrorException && err.value.tag === "Invalid"` (`err.value.code`, `err.value.reason`) |
| Serde-style enum tags | Discriminated `{ tag: "VariantName", ... }` |

### Node.js (replacing NAPI-RS with BoltFFI WASM)

- Replace `createRequire` + `require("../../bindings-node/index.js")` with:
  ```ts
  import * as contract from "../generated/<crate>_node.js";
  await contract.initialized;
  ```
- Pass incoming Node `Buffer` payloads directly (`Buffer` already extends `Uint8Array` — avoid `new Uint8Array(buf)` copies) along with `contract.HostFormat.Json` / `HostFormat.Binary` to `*_Host(...)` functions.
- Match enum variants via `value.tag === "VariantName"` and catch `contract.PactumBindErrorException`.
- Remove hand-written `*.generated.ts` NAPI mirror interfaces — import types directly from `<crate>_node.js`.

### Python (CPython C-extension wheel)

- Install the wheel generated under `<out>/wheelhouse/<crate>-*.whl`:
  ```bash
  pip install --force-reinstall --no-deps --no-index <out>/wheelhouse/<crate>-*.whl
  ```
- Remove `sys.path.insert(..., "generated")`; `import <crate> as contract` directly.
- Replace `except contract.PactumBindError.Invalid as err:` with:
  ```python
  except contract.PactumBindErrorException as exc:
      error = exc.error
      if isinstance(error, contract.PactumBindErrorInvalid):
          ...
  ```
- **Callback trait methods:** In BoltFFI `0.33.2`, exported `async fn` calls remain `await`-able via `asyncio`, while Python callback trait classes are plain classes (no base class needed) with **synchronous** methods returning `(True, result)` or `(False, pactum_bind_error)`.

### Kotlin / Android (Direct JNI)

- Remove `implementation("net.java.dev.jna:jna:...")` from `app/build.gradle.kts`.
- Change imports from `uniffi.<crate>.*` to `pactum.<crate>.*`.
- Change `PactumBindException` catches to `PactumBindError`.
- Replace bare `cargo ndk build` commands with:
  ```bash
  cargo pactum bindgen --lang kotlin --crate <pkg> --out app/src/main/java --lib-out app/src/main/jniLibs
  ```
  `--lib-out` runs `boltffi pack android`, which compiles `jni/jni_glue.c` and links `lib<crate>.a` into `jniLibs/<abi>/lib<crate>.so` matching `val androidLibrary = "<crate>"`.

### Swift / iOS / macOS

- Update bridging header from `#include "<crate>FFI.h"` to `#include "Generated/boltffi.h"` (a `module.modulemap` is also written alongside `boltffi.h`).
- Rename enum case switches to lowerCamelCase: `.invalid(...)`, `.host(...)`, `.codec(...)`, `.frameTooLarge(...)`.

### C# / .NET

- Replace `using uniffi.<crate>;` with `using Pactum.<PascalCrate>;`.
- Replace `<PascalCrate>Methods.Foo(...)` with `<PascalCrate>.Foo(...)`.
- Replace `catch (PactumBindException.Invalid invalid)` (`invalid.@code`) with `catch (PactumBindErrorException ex) when (ex.Error is PactumBindError.Invalid invalid)` (`invalid.Code`, `invalid.Reason`).

### Java (JVM)

- Package `pactum.<crate>`, entry class `<PascalCrate>`, direct JNI.

### Go (Removed)

- `--lang go` / `uniffi-bindgen-go` are removed. Ask the user or choose based on project context:
  - Keep Go over static OpenAPI 3.1 (`cargo pactum openapi -p <pkg> --out openapi.json`), or
  - Replace a thin Go contract host with a Node.js host (`node:http` + `node:sqlite`) importing the frontend's `<crate>_node.js` WASM build.

---

## Phase 4: Common failure modes

| Symptom | Cause & fix |
|---|---|
| `the trait bound MyStruct: Copy is not satisfied` under `--features boltffi` | Add `Copy` to `#[derive(...)]` on primitive-only `#[export]` structs. |
| Android `UnsatisfiedLinkError` or missing `Java_*` JNI symbols | Do not build `.so` with bare `cargo ndk`; use `cargo pactum bindgen --lang kotlin --out ... --lib-out .../jniLibs` (`boltffi pack android`) so `jni/jni_glue.c` is compiled and linked. |
| Python `TypeError` / coroutine returned from callback trait | BoltFFI Python callback methods are sync and return `(True, value)` / `(False, err)`. |
| `boltffi pack wasm` fails with `tsc: command not found` | Install `typescript` and `@types/node` in the host `package.json` (`npm install`). |
| `cargo pactum doctor` warns about `@boltffi/runtime` mismatch | Pin `"@boltffi/runtime": "0.33.2"` in the host app `package.json` (not inside `out/package.json`). |

---

## Phase 5: Mandatory verification gates

Run every applicable check and report results before finishing:

```bash
cargo test --workspace
cargo test -p <contract-crate> --features boltffi
cargo clippy --workspace --all-targets -- -D warnings
cargo pactum check
cargo pactum doctor
cargo pactum diff --against <prev-git-ref> -p <contract-crate>
```

Also verify each affected target surface:
- JS/TS & React: `tsc --noEmit` + app build/tests
- Python: wheel install + `pytest` / `TestClient`
- C#: `dotnet build` / `dotnet test`
- Swift: `swiftc -typecheck` or `xcodebuild`
- Android: `cargo pactum bindgen --lang kotlin ... --lib-out ...` + `./gradlew :app:assembleDebug`
