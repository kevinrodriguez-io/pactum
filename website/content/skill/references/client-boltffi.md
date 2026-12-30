# Clients (BoltFFI: Swift, Kotlin, Java, Browser & Node.js WASM)

Swift, Kotlin, Java, and Browser/Node.js WASM clients call `*_host` encode, send over their own HTTP or WebSocket stack, then call `*_host` decode.

1. **Initialize WASM once (JS/TS only):**
   - **Browser / Vite:** `import init from "./generated/my_contract"; await init(await fetch(new URL("./generated/my_contract_bg.wasm", import.meta.url)));`
   - **Node.js ESM:** `import * as contract from "../generated/my_contract_node.js"; await contract.initialized;`
2. Build a command or body value in the generated bindings (in TypeScript, tagged enums are plain discriminated unions using `tag`, e.g. `{ tag: "JoinGroup", name }`, and `Option<T>` maps to `T | null`).
3. Encode and run shared/client checks via `encodePeerCommandHost(value: command, format: .json)` (Swift) / `encodePeerCommandHost(command, HostFormat.JSON)` (Kotlin) / `encodePeerCommandHost(command, HostFormat.Json)` (TS) or client-scoped `encodeCreateUserBodyClientHost(...)` -> `Data` / `ByteArray` / `Uint8Array`.
4. Send via `URLSession`, `OkHttp`, or `fetch`: destructure `const { method, path } = routeOf(Endpoint.CreateUser)` for static routes, or use traversal-safe `formatPath(Endpoint.ListTodos, [userId.toString()])` for parameterized/wildcard routes (in Kotlin: `val (_, method, path, _, _) = routeOf(Endpoint.CREATE_GROUP)`).
5. Decode response bytes with `decodePeerServerFrameHost(bytes: data, format: .json)` (in JS/TS pass `new Uint8Array(await response.arrayBuffer())`).
6. Handle structured errors directly with zero JSON parsing:
   - **Swift:** `catch let error as PactumBindError` -> switch `.invalid(let code, let reason, let issues)`, `.host(let code, let reason)`, `.codec(let reason)`, `.frameTooLarge(...)`.
   - **Kotlin:** `catch (err: PactumBindError.Invalid)` (`err.code`, `err.reason`, `err.issues`) / `PactumBindError.Host` (`package pactum.<lib_name>`).
   - **TypeScript (Browser & Node):** `if (err instanceof PactumBindErrorException)` -> switch `err.value.tag` (`"Invalid"`, `"Host"`, `"Codec"`, `"FrameTooLarge"`).
   - **C#:** `catch (PactumBindErrorException ex) when (ex.Error is PactumBindError.Invalid invalid)` (`invalid.Code`, `invalid.Reason`, `invalid.Issues`).
   - **Python:** `except contract.PactumBindErrorException as exc:` -> check `isinstance(exc.error, contract.PactumBindErrorInvalid)` / `PactumBindErrorHost`.

Pin `boltffi = "=0.33.2"`, `boltffi_cli` `0.33.2`, and `@boltffi/runtime@0.33.2`, and generate bindings with `cargo pactum bindgen --lang <python|kotlin|swift|java|cs|wasm> [--features client|server]` so scaffolding and bindgen never skew and client binaries only compile client-scoped logic.

Contract crates shipping mobile/WASM bindings use `crate-type = ["cdylib", "staticlib", "rlib"]`. Note that BoltFFI promotes primitive-only structs (e.g. `OkView { ok: bool }`) to zero-copy direct structs requiring `#[derive(Copy)]`, and in C# enum variant fields cannot share the enclosing variant's PascalCase name (use `#[serde(rename = "event")] payload: BoardEvent` when a variant is named `Event`). Clients validate on encode before bytes leave the device, and run any shared business logic (calculations, state transitions, permission/eligibility checks, derived UI state, parsers, and live form validation) via `#[pactum::export] pub fn` or `#[boltffi::export]` (see [business-logic.md](business-logic.md)).

## BoltFFI Performance Best Practices

Keep wire codecs strictly at IO boundaries (HTTP, WebSocket, disk, DB) and let BoltFFI's direct ABI handle everything in memory:

1. **Never JSON/MessagePack-encode across in-memory FFI.** Use `validate_<model>_host(value)` for direct in-memory validation/normalization and `#[pactum::export] pub fn` for pure logic instead of round-tripping through `encode*Host` / `decode*Host`.
2. **Avoid double FFI crossings on form submit.** `encode*Host` already runs normalization, validation, and wire encoding in a single call. Call `validate*Host` / draft validators for live hints, then submit straight through `encode*Host` (only keep a separate pre-check when it enforces state not carried by the request body, such as a live WIP count).
3. **Use zero-copy Rust signatures.** Derive `Copy` on primitive-only `#[export]` structs (direct C-ABI / packed passing with zero wire encoding) and take `&str` and primitive `&[T]` (`&[u8]`, `&[i32]`, `&[f64]`) on synchronous `#[pactum::export] pub fn` so BoltFFI borrows caller memory without allocating a Rust `String` or `Vec<T>`. (Async exports require owned values across `.await`, which `#[pactum::export]` lowers automatically.)
4. **Avoid redundant JS/TS & Node buffer copies and per-frame codec allocations:**
   - **Browser `fetch`:** BoltFFI's WASM `takeBytes()` already copies out of WASM memory into a fresh owned `Uint8Array<ArrayBuffer>`. Pass `body: bytes as Uint8Array<ArrayBuffer>` — never copy again with `bytes.slice()`.
   - **Node.js UTF-8 & buffers:** Hoist `const utf8Decoder = new TextDecoder();` (and `TextEncoder`) to module scope and call `utf8Decoder.decode(bytes)` instead of copying via `Buffer.from(bytes).toString("utf8")`. Pass incoming Node `Buffer` chunks directly to `decode*Host` (`Buffer` already extends `Uint8Array`; avoid `new Uint8Array(buf)`).
   - **Prefer `HostFormat.Binary` for binary WebSockets and internal RPCs:** Sends and receives raw `Uint8Array` / `Data` / `ByteArray` directly without UTF-8 encoding/decoding overhead.
5. **Never decode through FFI only to re-stringify.** Match on the typed discriminated union (`frame.tag`, Swift `enum`, Kotlin `sealed class`) directly instead of calling `JSON.stringify(decode*Host(...))`.
6. **Memoize or batch UI loops.** Memoize render-time FFI calls (`useMemo` keyed on real dependencies) so unrelated keystrokes do not re-cross WASM/JNI/Swift FFI on every item. For hot loops over large collections, export one batch `#[pactum::export] pub fn` taking a slice/list rather than making `N` individual FFI calls per frame.
