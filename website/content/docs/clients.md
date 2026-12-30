---
title: Client Tracks
description: Choose between Shared Rust Codecs & Logic (BoltFFI), Zero-WASM Typed TypeScript Client (pactum-client), or OpenAPI 3.1.
section: Hosts & Clients
order: 11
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

**Kotlin (Android / JVM):**

```kotlin
val (_, method, path, _, status) = routeOf(Endpoint.CREATE_GROUP)
```

For split isomorphic builds, pin `boltffi = "=0.33.2"` and run `cargo pactum bindgen --lang <target> --features client`.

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
