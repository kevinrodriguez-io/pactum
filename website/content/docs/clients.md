---
title: Client Tracks
description: Choose between Shared Rust Codecs & Logic (BoltFFI), Zero-WASM Typed TypeScript Client (pactum-client), or OpenAPI 3.1.
section: Hosts & Clients
order: 14
keywords:
  - rust to typescript http websocket client
  - pactum-client npm
  - zero wasm typescript api client rust
  - react boltffi wasm bindings
  - swift ios kotlin android rust boltffi client
  - openapi 3.1 client track
---

`pactum` supports three distinct client consumption tracks so each frontend or mobile app chooses the exact trade-off between shared client-side execution and bundle weight.

## Track 1: Shared Rust Codec & Logic (Swift, Kotlin, Java, Browser & Node.js WASM)

Swift, Kotlin, Java, and Browser/Node.js WASM clients run the exact same Rust normalization, validation, and `#[export] pub fn` business logic locally in memory before bytes leave the device:

1. Build a command or request body using generated native types (in TypeScript, tagged enums use a plain `tag` discriminator and `Option<T>` maps to `T | null`).
2. Encode and validate via `encodePeerCommandHost(...)` (or client-scoped `encodeCreateUserBodyClientHost(...)`).
3. Send bytes using `URLSession`, `OkHttp`, or `fetch` with `routeOf(Endpoint)` / traversal-safe `formatPath(Endpoint, args)`.
4. Decode response bytes with `decode*Host(...)` (in JS/TS pass `new Uint8Array(await res.arrayBuffer())`).
5. Catch structured `PactumBindError` / `PactumBindErrorException` to inspect `code`, `reason`, and `issues` (`field`, `code`, `reason`) directly with no JSON parsing required.

**TypeScript (Browser BoltFFI WASM):**

```ts
import init, { Endpoint, HostFormat, formatPath, routeOf } from "./generated/todos_contract";

await init(await fetch(new URL("./generated/todos_contract_bg.wasm", import.meta.url)));

const { method, colonPath } = routeOf(Endpoint.ListTodos);
const path = formatPath(Endpoint.ListTodos, [userId.toString()]);
const res = await fetch(`${api}${path}`, { method });
```

**Swift (iOS / macOS — excerpt from `examples/group-chat/client-swiftui/GroupChatModel.swift`):**

```swift
do {
    let bytes = try encodeGroupCommandHost(value: command, format: .json)
    let text = String(decoding: bytes, as: UTF8.self)
    task?.send(.string(text)) { _ in }
} catch let error as PactumBindError {
    lines.append("validation error: \(error)")
}

guard let frame = try? decodeGroupServerFrameHost(bytes: data, format: .json) else { return nil }
switch frame {
case .joined(_, let member): return "\(member) joined"
case .ack(_, let messageId): return "ack #\(messageId)"
case .ok: return "ok"
case .event(let event): /* switch on GroupEvent */
case .error(_, let reason): return "error: \(reason)"
}
```

**Kotlin (Android / JVM — excerpt from `examples/group-chat/client-kotlin/GroupChatWindow.kt`):**

```kotlin
import pactum.group_chat_contract.GroupCommand
import pactum.group_chat_contract.GroupServerFrame
import pactum.group_chat_contract.HostFormat
import pactum.group_chat_contract.decodeGroupServerFrameHost
import pactum.group_chat_contract.encodeGroupCommandHost

fun send(command: GroupCommand) {
    val text = encodeGroupCommandHost(command, HostFormat.JSON).toString(Charsets.UTF_8)
    socket.send(text)
}

override fun onMessage(webSocket: WebSocket, text: String) {
    val frame = runCatching {
        decodeGroupServerFrameHost(text.toByteArray(Charsets.UTF_8), HostFormat.JSON)
    }.getOrNull()
    onLine(frame?.let(::describe) ?: text)
}
```

For typed HTTP route binding in Kotlin, call `val (_, method, path, _, status) = routeOf(Endpoint.CREATE_GROUP)`.

For split isomorphic builds, pin `boltffi = "=0.33.2"` and run `cargo pactum bindgen --lang <target> --features client`.

### BoltFFI Performance Best Practices

Wire formats (`HostFormat.Json` and `HostFormat.Binary`) exist strictly for **IO edges** (HTTP requests/responses, WebSocket frames, disk, or database storage). Inside your application process, keep calls direct over BoltFFI:

1. **Use direct in-memory calls instead of JSON/MsgPack round-trips.** Call generated `validate<Model>Host(value)` for in-memory model normalization/validation and `#[pactum::export] pub fn` for pure business logic — never serialize to JSON bytes just to cross FFI.
2. **Validate and encode in one crossing on submit.** `encode*Host(body, format)` runs normalization, validation, and serialization in a single call. Use `validate*Host` or draft helpers for live form hints, then send directly through `encode*Host` on submit instead of validating twice.
3. **Avoid redundant JS/TS buffer copies and per-frame codec allocations.**
   - **Browser `fetch`:** BoltFFI's WASM `takeBytes()` already returns a freshly owned `Uint8Array<ArrayBuffer>`. Pass it straight to `fetch` without `.slice()`:

     ```ts
     const payload = encodeCreateTodoBodyHost(body, HostFormat.Json);
     await fetch(`${api}${path}`, {
       method,
       headers: { "content-type": "application/json" },
       body: payload as Uint8Array<ArrayBuffer>, // zero extra copy (avoid payload.slice())
     });
     ```

   - **WebSockets:** Hoist `const utf8Encoder = new TextEncoder();` and `const utf8Decoder = new TextDecoder();` to module scope rather than allocating per frame. Better yet, use `HostFormat.Binary` (MessagePack) over binary WebSockets so `Uint8Array` / `Data` / `ByteArray` payloads cross with zero UTF-8 conversion.
4. **Consume decoded typed unions directly — never decode and re-stringify.** Match on `frame.tag` (TS), `switch frame` (Swift), or `when (frame)` (Kotlin) directly rather than calling `JSON.stringify(decode*Host(...))`.
5. **Memoize or batch UI list work.** Wrap render-time FFI calls in `useMemo` (or platform equivalents) keyed only on the values they depend on so unrelated keystrokes do not re-cross WASM/JNI/Swift FFI. For large lists, export a single batch `#[pactum::export] pub fn` rather than making `N` calls per frame.

## Track 2: Zero-WASM Typed TypeScript Client (`pactum-client`)

TypeScript frontends, Node/Bun/Deno services, and edge workers that want end-to-end typed HTTP and WebSocket clients with zero `.wasm` payload use the standalone zero-dependency [`pactum-client`](https://www.npmjs.com/package/pactum-client) runtime:

```bash
npm install pactum-client

# Generate a single-file typed client
cargo pactum ts -p my-contract --client --out src/api.generated.ts

# Or split types and runtime client
cargo pactum ts -p my-contract --out src/api.types.d.ts
cargo pactum ts -p my-contract --client --types-import ./api.types --out src/api.client.ts
```

### HTTP Usage (`fetch` or custom transport)

```ts
import { createClient } from "./api.generated";

const api = createClient({
  baseUrl: "https://api.example.com",
  headers: async () => ({ Authorization: `Bearer ${await getToken()}` }),
  requestInit: { credentials: "include" },
});
```

Plug in `axios`, `ky`, `ofetch`, or any custom HTTP layer via `PactumTransport<RequestOptions>`:

```ts
import axios, { type AxiosRequestConfig } from "axios";
import { createClient, type PactumTransport } from "./api.generated";

const transport: PactumTransport<AxiosRequestConfig> = async (req, config) => {
  const res = await axios.request({
    ...config,
    method: req.method,
    url: req.path,
    params: req.query,
    headers: { ...req.headers, ...config?.headers },
    data: req.body,
  });
  return res.data;
};

const api = createClient({ transport });
```

### WebSocket Usage (Correlated Replies & Events)

```ts
import { createWsClient } from "./api.generated";

const ws = createWsClient({
  url: "wss://api.example.com/ws",
  defaultTimeoutMs: 10_000,
});

const unsubscribe = ws.onEvent((event) => {
  console.log("server event:", event);
});
```

`createWebSocketTransport` supports browser `WebSocket`, Node `ws`, connect-time frame queuing, FIFO async `Blob`/binary decoding, `AbortSignal`, `timeoutMs`, and structured `PactumWsError` handling.

## Track 3: Zero-WASM OpenAPI 3.1 Consumers

Frontends or third-party services in any language fetch `/openapi.json` (served from `contract_openapi_json()` or generated with `cargo pactum openapi`), resolve routes by `operationId`, and rely on the server's Rust `decode_*` and shared business-logic pass to return structured `422` `{ code, reason, issues }` responses.
