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
