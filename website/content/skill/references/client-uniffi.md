# Clients (UniFFI & WASM2)

Swift, Kotlin, and browser WASM2 clients call `*_host` encode, send over their own HTTP or WebSocket stack, then call `*_host` decode.

1. Build a command or body value in the generated bindings.
2. Encode and run shared/client checks via `encodePeerCommandHost(value: command, format: .json)` or client-scoped `encodeCreateUserBodyClientHost(value: body, format: .json)` -> `Data` / `ByteArray` / `Uint8Array`.
3. Send via `URLSession`, `OkHttp`, or `fetch`: destructure `const { method, path } = routeOf(Endpoint.CreateUser)` for static routes, or use traversal-safe `formatPath(Endpoint.ListTodos, [userId.toString()])` for parameterized/wildcard routes (in Kotlin: `val (_, method, path, _, _) = routeOf(Endpoint.CREATE_GROUP)`).
4. Decode response bytes with `decodePeerServerFrameHost(bytes: data, format: .json)` (or the response type named in `contract_operations()`).
5. On `PactumBindError::Invalid` (Kotlin/C#: `PactumBindException.Invalid`), inspect `code`, `reason`, and `issues` (`Vec<PactumIssue>` with `field`, `code`, `reason`) directly with no parsing needed. Handle `PactumBindError::Host` (`PactumBindException.Host`) for host resolver / infrastructure failures (`code`, `reason`).

Pin `uniffi = "=0.31.2"` and generate bindings with `cargo pactum bindgen --lang <python|kotlin|swift|wasm|node|go|cs> [--features client|server]` (or set `wasm2.features: [uniffi, client]` in `ubrn.config.yaml`) so scaffolding and bindgen never skew and client binaries only compile client-scoped logic.

Contract crates shipping mobile/WASM bindings use `crate-type = ["cdylib", "staticlib", "rlib"]`. Clients validate on encode before bytes leave the device, and run any shared business logic (calculations, state transitions, permission/eligibility checks, derived UI state, parsers, and live form validation) via `#[pactum::export] pub fn` or `#[uniffi::export]` (see [business-logic.md](business-logic.md)), so every client surface stays consistent with the server.
