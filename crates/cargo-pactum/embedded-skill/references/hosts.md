# Hosts & Idiomatic Route Binding

After decode, the host matches the Rust / BoltFFI value with its own control flow and database client. Rust never routes, dispatches, or touches IO.

## Typed HTTP route descriptors

Declare operations with `@ METHOD "/path" = status` metadata in `pactum::contract!`:

```rust
pactum::contract! {
    name: "todos",
    operations: [
        list_users() -> UserListView @ GET "/api/users" = 200,
        create_user(CreateUserBody) -> UserView @ POST "/api/users" = 201,
    ],
    models: [CreateUserBody, UserView, UserListView, ErrorView],
}
```

`pactum::contract!` accepts `{id}` or `:id` parameters and trailing `{*rest}` wildcards, validates no duplicate names or mid-path wildcards at compile time, and exports defaults with zero extra arguments:

- `route_of(Endpoint)` -> `PactumRoute { name, method, path, pattern, status, colon_path, segments }` (`path` uses `{id}` / `{*rest}`, `colon_path` uses `:id` / `*rest`, `pattern` uses `METHOD /{id}` & `/{rest...}`).
- `route_with(Endpoint, PactumPathStyle)` / `Endpoint::*.path_with(PathStyle)` renders any specific preset: `Brace` (`/{id}`, `/{rest}` OpenAPI 3.1), `BraceStar` (`/{*rest}` Axum), `BraceDots` (`/{rest...}`), `BracePath` (`/{rest:path}` FastAPI), `ColonStar` (`/*rest` Express 5), `ColonWildcard` (`/*` Fastify/Hono), `Angle` (`/<id>`, `/<path:rest>` Flask).
- `segments` (`Static` | `Param` | `Wildcard`) lets any custom router format its own template directly.

### Python (FastAPI + Flask via BoltFFI C-extension wheel)

```python
import todos_contract as contract  # installed from generated/wheelhouse/*.whl

r = contract.route_of(contract.Endpoint.CREATE_USER)

class SqliteUserStore:
    # BoltFFI Python callback trait methods are synchronous and return (ok, value_or_error).
    def email_available(self, email: str) -> tuple[bool, bool | contract.PactumBindError]:
        row = DB.execute("SELECT 1 FROM users WHERE email = ? LIMIT 1", (email,)).fetchone()
        return (True, row is None)

@app.api_route(r.path, methods=[r.method], status_code=r.status)
async def create_user(request: Request):
    try:
        body = await contract.decode_create_user_body_server_async_host(
            await request.body(), contract.HostFormat.JSON, SqliteUserStore()
        )
    except contract.PactumBindErrorException as exc:
        if isinstance(exc.error, contract.PactumBindErrorInvalid): ...
        if isinstance(exc.error, contract.PactumBindErrorHost): ...

# FastAPI wildcard (`/{filepath:path}`) or Flask (`/<path:filepath>`)
rf = contract.route_with(contract.Endpoint.READ_FILE, contract.PactumPathStyle.BRACE_PATH)
```

### Rust (Axum + `pactum-axum`)

Add the separate `pactum-axum` crate to your Axum host crate (never to `*-contract` or `*-logic` crates; `cargo pactum check` bans it there) for compile-time typed operation routing (`ops::*`), strict `Content-Type` enforcement (`415`), RFC 9110 JSON/MessagePack negotiation, validated extractors (`OpInput`, `OpInputScoped`, `OpInputAsync`), per-route response frame limits (`pactum_route_with_max_frame_bytes`), and `400`/`413`/`415`/`422`/`503` `PactumError` responses:

```rust
use axum::{extract::State, Router};
use contacts_contract::{contract_openapi_json, ops, ContactView};
use pactum_axum::{OpInput, PactumError, PactumRouterExt};

let router = Router::new()
    .pactum_route::<ops::ListContacts, _, _>(list_contacts)
    .pactum_route::<ops::CreateContact, _, _>(create_contact)
    .pactum_route::<ops::DeleteContact, _, _>(delete_contact)
    .pactum_openapi("/openapi.json", contract_openapi_json)
    .with_state(app);
```

For manual Axum or non-Axum Rust routers, `Endpoint::*.path()` and `Endpoint::*.route()` remain available directly.

### C# (ASP.NET Core + BoltFFI)

```csharp
using Pactum.KanbanContract;

var createRoute = KanbanContract.RouteOf(Endpoint.CreateCard);

app.MapPost(createRoute.Path, async (HttpRequest req, BoardDb db) =>
{
    using var ms = new MemoryStream();
    await req.Body.CopyToAsync(ms);
    CreateCardBody body;
    try
    {
        body = KanbanContract.DecodeCreateCardBodyHost(ms.ToArray(), HostFormat.Json);
    }
    catch (PactumBindErrorException ex) when (ex.Error is PactumBindError.Invalid invalid)
    {
        var err = KanbanContract.EncodeErrorViewHost(new ErrorView(invalid.Code, invalid.Reason), HostFormat.Json);
        return Results.Bytes(err, "application/json", statusCode: StatusCodes.Status422UnprocessableEntity);
    }
    var card = db.CreateCard(body);
    return Results.Bytes(KanbanContract.EncodeCardViewHost(card, HostFormat.Json), "application/json", statusCode: createRoute.Status);
});
```

### Node.js (Express / Fastify / WS via BoltFFI WASM)

Node.js servers consume the exact same BoltFFI WASM package as browser apps — zero separate native addon crate, full TypeScript discriminated unions, and typed `PactumBindErrorException` errors:

```ts
import * as contract from "../generated/peer_chat_contract_node.js";

await contract.initialized;
const FORMAT = contract.HostFormat.Json;
const utf8Decoder = new TextDecoder();

const command = contract.decodePeerCommandHost(payload, FORMAT);
if (command.tag === "SendMessage") {
  const cleanBody = contract.validateDirectMessage(handle, command.toPeer, command.body);
  const outBytes = contract.encodePeerServerFrameHost(
    { tag: "MessageAck", id: command.clientId, messageId: BigInt(rowId) },
    FORMAT,
  );
  // Reuse a module-level TextDecoder (avoid copying with Buffer.from(outBytes)),
  // or send `outBytes` directly when using HostFormat.Binary.
  socket.send(utf8Decoder.decode(outBytes));
}
```

> **Performance tip:** Pass Node `Buffer` request/frame payloads directly to `decode*Host` (a `Buffer` is already a `Uint8Array` — do not wrap it in `new Uint8Array(buf)`), reuse module-level `TextEncoder`/`TextDecoder` singletons, and use `HostFormat.Binary` for binary WebSocket or internal RPC frames. See [client-boltffi.md](client-boltffi.md) for all BoltFFI performance best practices.

### Isomorphic languages (TS/JS, Swift, Kotlin, Java, C#) & scoped validation

- **Mode A (single shared binding package):** Omit `feature = "..."` on `scope(server, ...)` / `scope(client, ...)`. Client code calls `encode_*` / `validate_*_client[Async]` without implementing server traits; server code implements server resolver traits and calls `decode_*_server[Async]`.
- **Mode B (stripped per-surface artifacts):** Add `feature = "server"` / `feature = "client"` to scopes and build with `cargo pactum bindgen --lang <target> --features server` (or `client`).
- **Error mapping:** Map `Error::Invalid` (`PactumBindError::Invalid`) to `422 Unprocessable Entity`, and `Error::Host` (`PactumBindError::Host`) to `502`/`503`.

### Zero-WASM OpenAPI clients

Clients that do not want a `.wasm` bundle fetch `/openapi.json` (from `contract_openapi_json()` or `cargo pactum openapi`), resolve routes by `operationId`, and rely on the server's Rust `decode_*` to normalize inputs and return `422` JSON `{ code, reason, issues }`.

## WebSocket host loop (Rust)

```rust
let command = decode_peer_command(&body, Format::Json)?;
match command {
    PeerCommand::SendEmoji { emoji, client_id } => {
        db.insert_emoji(&emoji, &client_id).await?;
        encode_emoji_ack(EmojiAck { ok: true }, Format::Json)
    }
    PeerCommand::SetTyping { typing } => {
        presence.set_typing(typing).await?;
        encode_ok_view(OkView { ok: true }, Format::Json)
    }
}
```

Do not reimplement business logic or field checks in the host. Discover contract fields from `*_catalog()` / OpenAPI / JSON Schema, enforce wire invariants in Rust decode, and call shared `#[export] pub fn` domain functions (see [business-logic.md](business-logic.md)) for calculations, state transitions, permissions, limits, scoring, derived state, and validation so all surfaces agree.
