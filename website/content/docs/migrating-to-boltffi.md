---
title: Migrating from 0.7 to 0.8 (BoltFFI 0.33.2)
description: Step-by-step upgrade guide from UniFFI, NAPI-RS, ubrn, and Go bindings to BoltFFI 0.33.2 across Rust contracts, Browser/Node.js WASM, Python, Kotlin, Swift, C#, and Java.
section: Hosts & Clients
order: 17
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

> **Using a coding agent?** Install the dedicated migration skill so Claude Code, Cursor, Codex, Antigravity, or Gemini CLI executes this checklist automatically:
>
> ```bash
> npx skills add kevinrodriguez-io/pactum --skill pactum-migrate-boltffi
> # or offline:
> cargo pactum skill --migration
> ```

---

## Who Needs to Migrate?

| Your setup | Impact |
|---|---|
| **Pure-Rust contract / `pactum-axum` / OpenAPI 3.1 / zero-WASM `pactum-client`** | **No breaking changes.** `Model`, `define_rule!`, `#[norm]`, `#[check]`, `#[constraint]`, `contract!`, `Endpoint`, `pactum-axum`, and `pactum-client` are unchanged. |
| **Polyglot FFI targets** (Swift, Kotlin, Java, C#, Python, Browser WASM, Node.js) | **Migrate to BoltFFI `0.33.2`.** One CLI (`boltffi`) and one Cargo feature (`boltffi`) replace UniFFI, NAPI-RS, `ubrn`, `uniffi-bindgen`, and `uniffi-bindgen-cs`. |
| **Go bindings (`uniffi-bindgen-go`)** | **Removed.** See [Go hosts & clients](#8-go-removed) below for alternatives. |

### What You Gain

- **One FFI engine across 7 foreign runtimes:** Swift, Kotlin (direct JNI, no JNA), Java, C#, Python (native CPython C-extension wheel, no `ctypes`), Browser WASM, and Node.js WASM.
- **Zero NAPI-RS mirror crates:** Delete `bindings-node/`, `napi`, `napi-derive`, `napi-build`, and hand-maintained TS/NAPI wrapper structs. One BoltFFI WASM/TypeScript package emits `bundler.js`, `web.js`, and `node.js` (`<crate>_node.js`) from a single build.
- **Direct wire-buffer performance:** BoltFFI encodes/decodes structs and tagged unions over flat binary buffers with zero JSON round-tripping across FFI, direct JNI on Android, and native C-extension wheels in Python.

---

## Quick Migration Checklist

1. Install `boltffi_cli` `0.33.2` and upgrade `cargo-pactum`.
2. Update contract `Cargo.toml` (`uniffi` / `uniffi-runtime-wasm` / `napi` -> `boltffi = "=0.33.2"`).
3. Update contract Rust sources (`setup_uniffi!` / `setup_napi!` -> `setup_boltffi!`, add `Copy` to primitive-only `#[export]` structs).
4. Delete obsolete toolchains (`uniffi-bindgen/`, `bindings-node/`, `ubrn.config.yaml`, `uniffi.toml`, Go bindings).
5. Update `pactum.toml` and regenerate bindings with `cargo pactum bindgen --all`.
6. Update each host/client call site using the per-target recipes below.
7. Run `cargo test --workspace`, `cargo pactum check`, `cargo pactum doctor`, and `cargo pactum diff --against <prev-tag>`.

---

## Step 1: Toolchain & Dependency Changes

Install the pinned BoltFFI CLI (or download the prebuilt binary from [BoltFFI v0.33.2 releases](https://github.com/boltffi/boltffi/releases/tag/v0.33.2)):

```bash
cargo install boltffi_cli --version 0.33.2
```

Ensure the `wasm32` target is installed if you build Browser or Node.js bindings:

```bash
rustup target add wasm32-unknown-unknown
```

### Workspace & Contract `Cargo.toml`

Remove `uniffi`, `uniffi-runtime-wasm`, `napi`, `napi-derive`, and `napi-build`, and replace them with a single optional `boltffi` dependency:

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

Remove these obsolete directories/files from your repository and workspace `members` / `exclude`:

- Standalone `uniffi-bindgen/` crate (no longer needed)
- `bindings-node/` (NAPI-RS wrapper crate)
- `ubrn.config.yaml` and `uniffi.toml`
- `crates/uniffi-bindgen-*` scripts or CI installs for `uniffi-bindgen-cs`, `uniffi-bindgen-go`, `ubrn`

### JS / TS `package.json` (Browser & Node.js)

Replace `uniffi-bindgen-react-native` and NAPI packages with the pinned `@boltffi/runtime` package (`boltffi pack wasm` also uses `tsc` + `@types/node` from `node_modules/.bin`):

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

---

## Step 2: Contract Crate Rust Changes

### 1. Swap Scaffolding Macro

```diff
-#[cfg(feature = "uniffi")]
-pactum::setup_uniffi!();
-
-#[cfg(feature = "napi")]
-pactum::setup_napi!();
+#[cfg(feature = "boltffi")]
+pactum::setup_boltffi!();
```

### 2. Add `Copy` to Primitive-Only `#[export]` Structs

BoltFFI promotes structs whose fields are all primitives (for example `bool`, integers, floats) to zero-copy direct structs, which requires `Copy`:

```diff
 #[export]
-#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
+#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Model)]
 pub struct OkView {
     pub ok: bool,
 }
```

If you forget `Copy` on a primitive-only `#[export]` struct, `cargo check --features boltffi` fails with a clear trait bound error pointing to that struct.

### 3. Update Direct FFI Exports and Macro Attributes

- Replace `#[cfg_attr(feature = "uniffi", ::uniffi::export)]` with `#[cfg_attr(feature = "boltffi", ::boltffi::export)]` (or `#[pactum::export]`).
- Remove any `napi` arguments from `#[pactum::export(...)]` or `#[cfg(feature = "napi")]` blocks.
- `#[pactum::async_trait]` is now uniformly `Send` across native and `wasm32` targets (no separate `?Send` branch).
- `#[pactum::export(feature = "...")]` continues to feature-gate all generated models, codecs, catalogs, reply enums, and async resolvers for split `server` / `client` builds.

---

## Step 3: `pactum.toml` & `cargo pactum bindgen`

Update your `[[target]]` entries in `pactum.toml`:

- **Removed languages:** `lang = "napi"` and `lang = "go"` are removed. Use `lang = "wasm"` for both Browser and Node.js targets.
- **Removed key:** Delete `no-format` / `no_format` from `[[target]]` (no longer accepted in `pactum.toml`).
- **Config files (`--config`):** Pass a `boltffi.toml` (or an overlay file located alongside `boltffi.toml`, which `cargo-pactum` passes to `boltffi --overlay`).
- **Python wheel builds:** `cargo pactum bindgen --lang python` runs `boltffi pack python` and writes a CPython C-extension wheel under `<out>/wheelhouse/`. Pass `--python <path>` (or `python = "..."` in `pactum.toml`, resolved relative to `pactum.toml`) to target a specific virtualenv; pass `--no-copy-lib` to generate `.py` sources only.
- **Android JNI `.so` builds:** `cargo pactum bindgen --lang kotlin --out <java-dir> --lib-out <jniLibs-dir>` runs `boltffi pack android` (compiling `jni/jni_glue.c` and linking `lib<crate>.a` into `jniLibs/<abi>/lib<crate>.so`). Without `--lib-out`, only `.kt` + `jni/` sources are generated.

Example `pactum.toml`:

```toml
[[target]]
lang = "python"
crate = "todos-contract"
features = ["server"]
out = "backend-python/generated"

[[target]]
lang = "wasm"
crate = "todos-contract"
features = ["client"]
out = "frontend-react/src/generated"
release = true

[[target]]
lang = "kotlin"
crate = "peer-chat-contract"
out = "client-android/app/src/main/java"

[[target]]
lang = "swift"
crate = "peer-chat-contract"
out = "client-ios/PeerChat/Generated"

[[target]]
lang = "cs"
crate = "kanban-contract"
out = "backend-aspnet/Generated"
lib-out = "backend-aspnet/native"
```

Regenerate everything:

```bash
cargo pactum bindgen --all
```

---

## Step 4: Per-Target Host & Client Migration

### 1. Browser / React (WASM)

**Initialization:**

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

**Byte buffers (`ArrayBuffer` -> `Uint8Array`) and optionals (`undefined` -> `null`):**

```diff
-const res = decodeTodoListViewHost(await response.arrayBuffer(), HostFormat.Json);
+const res = decodeTodoListViewHost(new Uint8Array(await response.arrayBuffer()), HostFormat.Json);

-const validated = validateTodoDraft(title, priority, due || undefined, "");
+const validated = validateTodoDraft(title, priority, due || null, "");
```

**Error handling (`PactumBindErrorException`):**

```diff
-import { PactumBindError } from "./generated/todos_contract";
+import { PactumBindErrorException } from "./generated/todos_contract";

 export function failureText(error: unknown): string {
-  if (PactumBindError.Invalid.instanceOf(error)) {
-    return `${error.inner.code}: ${error.inner.reason}`;
-  }
-  if (PactumBindError.Host.instanceOf(error)) {
-    return `${error.inner.code}: ${error.inner.reason}`;
-  }
+  if (error instanceof PactumBindErrorException) {
+    const value = error.value;
+    switch (value.tag) {
+      case "Invalid":
+      case "Host":
+        return `${value.code}: ${value.reason}`;
+      case "Codec":
+        return `CODEC: ${value.reason}`;
+      case "FrameTooLarge":
+        return `FRAME_TOO_LARGE: ${value.reason}`;
+    }
+  }
   return error instanceof Error ? error.message : String(error);
 }
```

**Discriminated unions (commands, events, envelopes):**

BoltFFI uses `{ tag: "VariantName", ... }` for Rust enums with fields (for example `{ tag: "SendMessage", toPeer, body, clientId }`).

---

### 2. Node.js (Replacing NAPI-RS with BoltFFI WASM)

Delete your `bindings-node/` crate and import the generated `<crate>_node.js` (or `node.js`) module directly. If you also have a React frontend for the same contract, **both** can share one generated WASM directory (browser imports `<crate>.js`, Node imports `<crate>_node.js` — see `examples/bookmarks/backend-node/server.mjs`).

```diff
-import { createRequire } from "node:module";
-const require = createRequire(import.meta.url);
-export const contract = require("../../bindings-node/index.js");
+import * as contract from "../generated/peer_chat_contract_node.js";
+await contract.initialized;
```

Update codec calls, enum tag checks, and error handling:

```diff
-const command = parseCommand(contract.decodePeerCommand(Buffer.from(data), "json"));
-if (command.command === "sendMessage") { ... }
+// Node Buffer already extends Uint8Array — pass it directly without wrapping in new Uint8Array(data).
+const command = contract.decodePeerCommandHost(data, contract.HostFormat.Json);
+if (command.tag === "SendMessage") { ... }
```

---

### 3. Python (FastAPI / CPython C-Extension Wheel)

1. **Install the generated wheel** instead of mutating `sys.path`:

   ```bash
   pip install --force-reinstall --no-deps --no-index generated/wheelhouse/<crate>-*.whl
   ```

   Remove `sys.path.insert(0, str(Path(__file__).resolve().parent / "generated"))` from your loader and `import <crate> as contract` directly.

2. **Update exception handling:**

   ```diff
   -except contract.PactumBindError.Invalid as error:
   -    payload = contract.encode_error_view_host(
   -        contract.ErrorView(code=error.code, reason=error.reason), FORMAT
   -    )
   +except contract.PactumBindErrorException as exc:
   +    error = exc.error
   +    if isinstance(error, contract.PactumBindErrorInvalid):
   +        payload = contract.encode_error_view_host(
   +            contract.ErrorView(code=error.code, reason=error.reason), FORMAT
   +        )
   +        return Response(content=payload, status_code=422, media_type="application/json")
   ```

3. **Update host-resolved async callback traits (important!):**
   In BoltFFI `0.33.2`, exported `async fn` functions remain `await`-able via `asyncio`, while Python callback trait implementations are **synchronous methods returning a `(ok, value_or_error)` tuple** (no base class inheritance required):

   ```diff
   -class SqliteUserStore(contract.UserStore):
   -    async def email_available(self, email: str) -> bool:
   -        row = DB.execute("SELECT 1 FROM users WHERE email = ? LIMIT 1", (email,)).fetchone()
   -        return row is None
   +class SqliteUserStore:
   +    def email_available(self, email: str) -> tuple[bool, bool | contract.PactumBindError]:
   +        row = DB.execute("SELECT 1 FROM users WHERE email = ? LIMIT 1", (email,)).fetchone()
   +        return (True, row is None)
   ```

---

### 4. Kotlin / Android (Direct JNI, Zero JNA)

1. **Remove JNA** from `app/build.gradle.kts`:

   ```diff
   -implementation("net.java.dev.jna:jna:5.14.0@aar")
   ```

2. **Update package imports and exception type** (`uniffi.*` -> `pactum.*`, `PactumBindException` -> `PactumBindError`):

   ```diff
   -import uniffi.peer_chat_contract.HostFormat
   -import uniffi.peer_chat_contract.PactumBindException
   -import uniffi.peer_chat_contract.encodePeerCommandHost
   +import pactum.peer_chat_contract.HostFormat
   +import pactum.peer_chat_contract.PactumBindError
   +import pactum.peer_chat_contract.encodePeerCommandHost

    try {
        val text = encodePeerCommandHost(command, HostFormat.JSON).toString(Charsets.UTF_8)
   -} catch (err: PactumBindException.Invalid) {
   +} catch (err: PactumBindError.Invalid) {
        onLine("${err.code}: ${err.reason}")
   -} catch (err: PactumBindException) {
   +} catch (err: PactumBindError) {
        onLine(err.message ?: "wire error")
    }
   ```

3. **Replace `cargo ndk` with `cargo pactum bindgen --lib-out` (`boltffi pack android`):**
   Bare `cargo ndk build` only builds the Rust library without compiling BoltFFI's `jni/jni_glue.c`. Use `--lib-out` so BoltFFI compiles `jni_glue.c` and links `lib<crate>.a` into `app/src/main/jniLibs/<abi>/lib<crate>.so` matching `androidLibrary`:

   ```bash
   export ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/28.2.13676358"
   rustup target add aarch64-linux-android x86_64-linux-android
   cargo pactum bindgen --lang kotlin --crate peer-chat-contract \
     --out app/src/main/java \
     --lib-out app/src/main/jniLibs
   ```

---

### 5. Swift / iOS / macOS

1. **Update bridging header** (or use the generated `module.modulemap` next to `boltffi.h`):

   ```diff
   -#include "peer_chat_contractFFI.h"
   +#include "Generated/boltffi.h"
   ```

   Update your Xcode project file reference from `<crate>.swift` to the generated PascalCase `<PascalCrate>BoltFFI.swift` (e.g. `PeerChatContractBoltFFI.swift`, and remove old `<crate>FFI.h` / `<crate>FFI.modulemap`).

2. **LowerCamelCase enum cases:**

   ```diff
    switch error {
   -case .Invalid(let code, let reason, _):
   +case .invalid(let code, let reason, _):
        return "\(code): \(reason)"
   +case .host(let code, let reason):
   +    return "\(code): \(reason)"
   -case .Codec(let reason):
   +case .codec(let reason):
        return "CODEC: \(reason)"
   -case .FrameTooLarge(let reason, _, _):
   +case .frameTooLarge(let reason, _, _):
        return "FRAME_TOO_LARGE: \(reason)"
    }
   ```

---

### 6. C# / .NET

1. **Update namespace & static entry class** (`uniffi.<crate>` -> `Pactum.<PascalCrate>`, `<PascalCrate>Methods` -> `<PascalCrate>`):

   ```diff
   -using uniffi.kanban_contract;
   +using Pactum.KanbanContract;

   -var listRoute = KanbanContractMethods.RouteOf(Endpoint.ListCards);
   -var body = KanbanContractMethods.DecodeCreateCardBodyHost(raw, HostFormat.Json);
   +var listRoute = KanbanContract.RouteOf(Endpoint.ListCards);
   +var body = KanbanContract.DecodeCreateCardBodyHost(raw, HostFormat.Json);
   ```

2. **Update exception catches** (`PactumBindException` -> `PactumBindErrorException` with PascalCase fields):

   ```diff
   -catch (PactumBindException.Invalid invalid)
   +catch (PactumBindErrorException ex) when (ex.Error is PactumBindError.Invalid invalid)
    {
   -    var errBytes = KanbanContractMethods.EncodeErrorViewHost(
   -        new ErrorView(invalid.@code, invalid.@reason),
   +    var errBytes = KanbanContract.EncodeErrorViewHost(
   +        new ErrorView(invalid.Code, invalid.Reason),
            HostFormat.Json
        );
        return Results.Bytes(errBytes, "application/json", statusCode: 422);
    }
   -catch (PactumBindException err)
   +catch (PactumBindErrorException ex)
   ```

---

### 7. Java (JVM)

Generate direct JNI bindings with `cargo pactum bindgen --lang java --crate <pkg> --out <dir>`. Generated classes live in package `pactum.<crate>` with entry class `<PascalCrate>`.

---

### 8. Go (Removed)

`uniffi-bindgen-go` and `--lang go` were dropped as part of moving to BoltFFI `0.33.2` (BoltFFI does not currently ship a Go backend). If you had a Go service or client:

- **Option A (keep Go over HTTP/OpenAPI):** Generate OpenAPI 3.1 from your Rust contract (`cargo pactum openapi -p <crate> --out openapi.json`) and use standard Go HTTP/OpenAPI codegen (e.g. `oapi-codegen`), while the Rust/Python/Node/C# host enforces validation.
- **Option B (migrate the thin host to Node.js or Rust):** For small HTTP hosts that previously wrapped the contract crate in Go, a zero-dependency Node.js server (`node:http` + `node:sqlite`) importing the existing frontend's `<crate>_node.js` WASM module eliminates maintaining a separate FFI target altogether (see `examples/bookmarks/backend-node/server.mjs`).

---

## Step 5: Verify the Migration

Run all four checks before merging:

```bash
# 1. Rust contract tests & feature-gated builds
cargo test --workspace
cargo test -p <your-contract> --features boltffi

# 2. Purity & skill spec lint
cargo pactum check

# 3. Toolchain & @boltffi/runtime version alignment
cargo pactum doctor

# 4. Confirm zero accidental wire-contract drift
cargo pactum diff --against <previous-tag-or-main> -p <your-contract>
```

`cargo pactum doctor` verifies `Cargo.lock` `boltffi = 0.33.2`, the installed `boltffi 0.33.2` CLI, `wasm32-unknown-unknown`, and every WASM host `package.json` `@boltffi/runtime` pin in one command.
