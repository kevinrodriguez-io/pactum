# Clients (UniFFI & WASM2)

Swift, Kotlin, and browser WASM2 clients call `*_host` encode, send over their own HTTP or WebSocket stack, then call `*_host` decode.

1. Build a command or body value in the generated bindings.
2. `encodePeerCommandHost(value: command, format: .json)` -> `Data` / `ByteArray` / `Uint8Array`.
3. Send via `URLSession`, `OkHttp`, or `fetch`: destructure `const { method, path } = routeOf(Endpoint.CreateUser)` for static routes, or use traversal-safe `formatPath(Endpoint.ListTodos, [userId.toString()])` for parameterized/wildcard routes (in Kotlin: `val (_, method, path, _, _) = routeOf(Endpoint.CREATE_GROUP)`).
4. Decode response bytes with `decodePeerServerFrameHost(bytes: data, format: .json)` (or the response type named in `contract_operations()`).
5. On `WireBindError::Invalid`, inspect `code`, `reason`, and `issues` (`Vec<WireIssue>` with `field`, `code`, `reason`) directly — no parsing needed.

Pin `uniffi = "=0.31.2"` and generate with the workspace `uniffi-bindgen` / `uniffi-bindgen-swift` / `uniffi-bindgen-go` binaries (`scripts/generate-bindings.sh`) so scaffolding and bindgen never skew.

Contract crates shipping mobile/WASM bindings use `crate-type = ["cdylib", "staticlib", "rlib"]`. Clients validate on encode before bytes leave the device — or run live form validation and UI state helpers via `#[wire::export] pub fn` or `#[uniffi::export]` (such as `validate_card_draft`, `allowed_next_columns`, `validate_todo_draft`, or `bookmark_domain`; see [business-logic.md](business-logic.md)) — while the server validates again on decode with the exact same normalizers, business rules, and error codes.
