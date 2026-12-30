---
title: Migrating from 0.7 to 0.8 (BoltFFI 0.33.2)
description: Step-by-step upgrade guide from UniFFI, NAPI-RS, ubrn, and Go bindings to BoltFFI 0.33.2 across Rust contracts, Browser/Node.js WASM, Python, Kotlin, Swift, C#, and Java.
section: Hosts & Clients
order: 14
badge: Guide
keywords:
  - migrate uniffi to boltffi pactum
  - replace napi-rs with boltffi wasm node
  - setup_uniffi to setup_boltffi
  - pactum boltffi 0.33.2 migration guide
  - android jni boltffi pack android
  - python boltffi wheel callback tuple
---

This guide walks through upgrading an existing `pactum` repository from the multi-backend FFI stack (**UniFFI `0.31.2` + NAPI-RS + `ubrn` / `wasm2` + `uniffi-bindgen-cs` + `uniffi-bindgen-go`**) to the unified **[BoltFFI `0.33.2`](https://github.com/boltffi/boltffi)** toolchain.

> **Using a coding agent?** Install the dedicated migration skill (`pactum-migrate-boltffi`) or fetch [`/migrate-skill.md`](/migrate-skill.md) so Claude Code, Cursor, Codex, Antigravity, or Gemini CLI executes this upgrade automatically:
>
> ```bash
> npx skills add kevinrodriguez-io/pactum --skill pactum-migrate-boltffi
> # or offline:
> cargo pactum skill --migration
> ```

## Who Needs to Migrate?

| Your setup | Impact |
|---|---|
| **Pure-Rust contract / `pactum-axum` / OpenAPI 3.1 / zero-WASM `pactum-client`** | **No breaking changes.** `Model`, `define_rule!`, `#[norm]`, `#[check]`, `#[constraint]`, `contract!`, `Endpoint`, `pactum-axum`, and `pactum-client` are unchanged. |
| **Polyglot FFI targets** (Swift, Kotlin, Java, C#, Python, Browser WASM, Node.js) | **Migrate to BoltFFI `0.33.2`.** One CLI (`boltffi`) and one Cargo feature (`boltffi`) replace UniFFI, NAPI-RS, `ubrn`, `uniffi-bindgen`, and `uniffi-bindgen-cs`. |
| **Go bindings (`uniffi-bindgen-go`)** | **Removed.** See [Go (Removed)](#8-go-removed) below. |

## Quick Migration Checklist

1. Install `boltffi_cli` `0.33.2` and upgrade `cargo-pactum`.
2. Update contract `Cargo.toml` (`uniffi` / `uniffi-runtime-wasm` / `napi` -> `boltffi = "=0.33.2"`).
3. Update contract Rust sources (`setup_uniffi!` / `setup_napi!` -> `setup_boltffi!`, add `Copy` to primitive-only `#[export]` structs).
4. Delete obsolete files (`uniffi-bindgen/`, `bindings-node/`, `ubrn.config.yaml`, `uniffi.toml`, Go bindings).
5. Update `pactum.toml` and regenerate bindings with `cargo pactum bindgen --all`.
6. Update each host/client call site using the per-target recipes below.
7. Verify with `cargo test --workspace`, `cargo pactum check`, `cargo pactum doctor`, and `cargo pactum diff --against <prev-tag>`.

## Step 1: Toolchain & Dependency Changes

Install the pinned BoltFFI CLI (or download the prebuilt binary from [BoltFFI v0.33.2 releases](https://github.com/boltffi/boltffi/releases/tag/v0.33.2)):

```bash
cargo install boltffi_cli --version 0.33.2
rustup target add wasm32-unknown-unknown   # for Browser & Node.js WASM
```

### Contract `Cargo.toml`

```diff
 [lib]
 crate-type = ["cdylib", "staticlib", "rlib"]

 [features]
 default = []
-uniffi = ["dep:uniffi"]
-napi = ["dep:napi", "dep:napi-derive"]
+boltffi = ["dep:boltffi"]
 server = []
 client = []

 [dependencies]
-uniffi = { version = "=0.31.2", optional = true }
-napi = { version = "3", optional = true }
-napi-derive = { version = "3", optional = true }
+boltffi = { version = "=0.33.2", optional = true }
-pactum = "0.7"
+pactum = "0.8"
 serde = { version = "1.0", features = ["derive"] }

-[target.'cfg(target_arch = "wasm32")'.dependencies]
-uniffi = { version = "=0.31.2", features = ["wasm-unstable-single-threaded"] }
-uniffi-runtime-wasm = "=0.31.2"
```

Remove obsolete directories and configs: `uniffi-bindgen/`, `bindings-node/`, `ubrn.config.yaml`, and `uniffi.toml`.

### JS / TS `package.json`

```diff
   "dependencies": {
-    "uniffi-bindgen-react-native": "..."
+    "@boltffi/runtime": "0.33.2"
   },
   "devDependencies": {
+    "@types/node": "^24.10.1",
+    "typescript": "^5.9.0"
   }
```

## Step 2: Contract Crate Rust Changes

1. **Replace scaffolding macros:**

   ```diff
   -#[cfg(feature = "uniffi")]
   -pactum::setup_uniffi!();
   -
   -#[cfg(feature = "napi")]
   -pactum::setup_napi!();
   +#[cfg(feature = "boltffi")]
   +pactum::setup_boltffi!();
   ```

2. **Add `Copy` to primitive-only `#[export]` structs:** BoltFFI promotes structs containing only primitive fields (`bool`, integers, floats) to zero-copy direct structs, which requires `#[derive(Copy)]`:

   ```diff
    #[export]
   -#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
   +#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Model)]
    pub struct OkView {
        pub ok: bool,
    }
   ```

3. **Update direct FFI exports:** Replace `#[cfg_attr(feature = "uniffi", ::uniffi::export)]` with `#[cfg_attr(feature = "boltffi", ::boltffi::export)]` (or `#[pactum::export]`), and remove any `napi` feature gates or attributes.

## Step 3: `pactum.toml` & `cargo pactum bindgen`

- Remove `lang = "napi"`, `lang = "go"`, and `no-format` / `no_format` from `[[target]]` entries.
- Use `lang = "wasm"` for both Browser and Node.js targets (one package emits `bundler.js`, `web.js`, and `node.js`).
- Pass `--config <path/to/boltffi.toml>` (or an overlay file alongside `boltffi.toml`).
- For Android `.so` packaging, pass `--lib-out app/src/main/jniLibs` on `--lang kotlin` so `boltffi pack android` compiles `jni/jni_glue.c` and links `lib<crate>.a`.
- For Python wheel builds, `boltffi pack python` writes a CPython C-extension wheel under `<out>/wheelhouse/` (use `--python <exe>` or `python = "..."` in `pactum.toml` to target a virtualenv).

Run `cargo pactum bindgen --all` to regenerate all targets.

## Step 4: Per-Target Host & Client Migration

### 1. Browser / React (WASM)

```diff
-import { uniffiInitAsync } from "./generated";
+import init from "./generated/todos_contract";

-uniffiInitAsync(new URL("./generated/todos_contract.wasm", import.meta.url)).then(() => {
-  createRoot(root).render(<App />);
-});
+fetch(new URL("./generated/todos_contract_bg.wasm", import.meta.url))
+  .then((response) => init(response))
+  .then(() => {
+    createRoot(root).render(<App />);
+  });
```

- Pass `new Uint8Array(await response.arrayBuffer())` instead of raw `ArrayBuffer`.
- Pass `null` instead of `undefined` for optional `Option<T>` parameters.
- Catch `PactumBindErrorException` and inspect `error.value.tag` (`"Invalid" | "Host" | "Codec" | "FrameTooLarge"`) instead of `PactumBindError.Invalid.instanceOf(error)`.
- Switch tagged enum checks to `{ tag: "VariantName", ... }`.

### 2. Node.js (Replacing NAPI-RS with BoltFFI WASM)

```diff
-import { createRequire } from "node:module";
-const require = createRequire(import.meta.url);
-export const contract = require("../../bindings-node/index.js");
+import * as contract from "../generated/peer_chat_contract_node.js";
+await contract.initialized;
```

```diff
-const command = parseCommand(contract.decodePeerCommand(Buffer.from(data), "json"));
-if (command.command === "sendMessage") { ... }
+// Node Buffer already extends Uint8Array — pass it directly without wrapping in new Uint8Array(data).
+const command = contract.decodePeerCommandHost(data, contract.HostFormat.Json);
+if (command.tag === "SendMessage") { ... }
```

### 3. Python (CPython C-Extension Wheel)

- Install `generated/wheelhouse/<crate>-*.whl` into your virtualenv and remove `sys.path.insert(...)`.
- Catch `contract.PactumBindErrorException as exc` and check `isinstance(exc.error, contract.PactumBindErrorInvalid)`.
- Implement host-resolved callback traits as plain classes with synchronous methods returning `(True, value)` / `(False, error)` tuples (exported `async fn` calls remain `await`-able via `asyncio`):

```python
class SqliteUserStore:
    def email_available(self, email: str) -> tuple[bool, bool | contract.PactumBindError]:
        row = DB.execute("SELECT 1 FROM users WHERE email = ? LIMIT 1", (email,)).fetchone()
        return (True, row is None)
```

### 4. Kotlin / Android (Direct JNI)

- Remove `implementation("net.java.dev.jna:jna:...")` from `app/build.gradle.kts`.
- Change imports from `uniffi.<crate>.*` to `pactum.<crate>.*` and `PactumBindException` to `PactumBindError`.
- Replace `cargo ndk` with `cargo pactum bindgen --lang kotlin --crate <pkg> --out app/src/main/java --lib-out app/src/main/jniLibs` (runs `boltffi pack android` so `jni/jni_glue.c` is compiled and linked into `lib<crate>.so`).

### 5. Swift / iOS / macOS

- Replace `#include "<crate>FFI.h"` in the bridging header with `#include "Generated/boltffi.h"`, and point Xcode at the generated `<PascalCrate>BoltFFI.swift`.
- Update enum cases to lowerCamelCase: `.invalid(...)`, `.host(...)`, `.codec(...)`, `.frameTooLarge(...)`.

### 6. C# / .NET

- Replace `using uniffi.<crate>;` with `using Pactum.<PascalCrate>;`.
- Replace `<PascalCrate>Methods.Foo(...)` with `<PascalCrate>.Foo(...)`.
- Replace `catch (PactumBindException.Invalid invalid)` (`invalid.@code`) with `catch (PactumBindErrorException ex) when (ex.Error is PactumBindError.Invalid invalid)` (`invalid.Code`, `invalid.Reason`).

### 7. Java (JVM)

Generate direct JNI bindings into package `pactum.<crate>` with entry class `<PascalCrate>` via `cargo pactum bindgen --lang java --crate <pkg> --out <dir>`.

### 8. Go (Removed)

`uniffi-bindgen-go` and `--lang go` were removed. Keep Go consumers on the static OpenAPI 3.1 HTTP boundary (`cargo pactum openapi`), or migrate thin HTTP contract hosts to Node.js (`node:http` + `node:sqlite`) sharing the frontend's BoltFFI WASM module (see `examples/bookmarks/backend-node/server.mjs`).

## Step 5: Verify the Migration

```bash
cargo test --workspace
cargo test -p <your-contract> --features boltffi
cargo pactum check
cargo pactum doctor
cargo pactum diff --against <previous-tag-or-main> -p <your-contract>
```
