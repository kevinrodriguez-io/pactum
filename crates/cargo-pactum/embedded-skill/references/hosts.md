# Hosts & Idiomatic Route Binding

After decode, the host matches the Rust / UniFFI / NAPI value with its own control flow and database client. Rust never routes, dispatches, or touches IO.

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

- `route_of(Endpoint)` -> `PactumRoute { name, method, path, pattern, status, colon_path, segments }` (`path` uses `{id}` / `{*rest}`, `colon_path` uses `:id` / `*rest`, `pattern` uses Go 1.22+ `METHOD /{id}` & `/{rest...}`).
- `route_with(Endpoint, PactumPathStyle)` / `Endpoint::*.path_with(PathStyle)` renders any specific preset: `Brace` (`/{id}`, `/{rest}` OpenAPI 3.1), `BraceStar` (`/{*rest}` Axum), `BraceDots` (`/{rest...}` Go), `BracePath` (`/{rest:path}` FastAPI), `ColonStar` (`/*rest` Express 5/Gin), `ColonWildcard` (`/*` Fastify/Hono/Echo), `Angle` (`/<id>`, `/<path:rest>` Flask).
- `segments` (`Static` | `Param` | `Wildcard`) lets any custom router format its own template directly.

### Python (FastAPI + Flask)

```python
r = contract.route_of(contract.Endpoint.CREATE_USER)

@app.api_route(r.path, methods=[r.method], status_code=r.status)
async def create_user(request: Request): ...

# FastAPI wildcard (`/{filepath:path}`) or Flask (`/<path:filepath>`)
rf = contract.route_with(contract.Endpoint.READ_FILE, contract.PactumPathStyle.BRACE_PATH)
```

### Go (`net/http` + Gin/Echo)

```go
mux := http.NewServeMux()
mux.HandleFunc(contract.RouteOf(contract.EndpointListBookmarks).Pattern, server.List)     // "GET /api/bookmarks"
mux.HandleFunc(contract.RouteOf(contract.EndpointCreateBookmark).Pattern, server.Create) // "POST /api/bookmarks"

// Express/Gin style default works directly without PathStyle:
// r.ColonPath -> "/files/*filepath"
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

### C# (ASP.NET Core + UniFFI)

```csharp
var createRoute = KanbanContractMethods.RouteOf(Endpoint.CreateCard);

app.MapPost(createRoute.Path, async (HttpRequest req, BoardDb db) =>
{
    using var ms = new MemoryStream();
    await req.Body.CopyToAsync(ms);
    CreateCardBody body;
    try
    {
        body = KanbanContractMethods.DecodeCreateCardBodyHost(ms.ToArray(), HostFormat.Json);
    }
    catch (PactumBindException.Invalid invalid)
    {
        var err = KanbanContractMethods.EncodeErrorViewHost(new ErrorView(invalid.@code, invalid.@reason), HostFormat.Json);
        return Results.Bytes(err, "application/json", statusCode: StatusCodes.Status422UnprocessableEntity);
    }
    var card = db.CreateCard(body);
    return Results.Bytes(KanbanContractMethods.EncodeCardViewHost(card, HostFormat.Json), "application/json", statusCode: createRoute.Status);
});
```

### Isomorphic languages (TS/JS, Swift, Kotlin, C#) & scoped validation

- **Mode A (single shared binding package):** Omit `feature = "..."` on `scope(server, ...)` / `scope(client, ...)`. Client code calls `encode_*` / `validate_*_client[Async]` without implementing server traits; server code implements server resolver traits and calls `decode_*_server[Async]`.
- **Mode B (stripped per-surface artifacts):** Add `feature = "server"` / `feature = "client"` to scopes and build with `cargo pactum bindgen --lang <target> --features server` (or `client`), or configure `wasm2.features` in `ubrn.config.yaml`.
- **Error mapping:** Map `Error::Invalid` (`PactumBindError::Invalid`) to `422 Unprocessable Entity`, and `Error::Host` (`PactumBindError::Host`) to `502`/`503`.

### Zero-WASM OpenAPI clients

Clients that do not want a `.wasm` bundle fetch `/openapi.json` (from `contract_openapi_json()` or `cargo pactum openapi`), resolve routes by `operationId`, and rely on the server's Rust `decode_*` to normalize inputs and return `422` JSON `{ code, reason, issues }`.

## WebSocket host loop (Rust / Node)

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

```ts
// Node via pactum::setup_napi!(): direct JS objects without JSON.parse,
// paired with generated TypeScript declarations from `contract_typescript()` / `cargo pactum typescript`.
import type { PeerCommand, PeerEvent, PeerServerFrame } from "./contract.generated.js";
const catalog = contract.peerCommandCatalog();
const command: PeerCommand = contract.decodePeerCommand(payload, "json");
const outBytes = contract.encodePeerServerFrame(frame, "json");
```

Do not reimplement business logic or field checks in the host. Discover contract fields from `*_catalog()` / OpenAPI / JSON Schema, enforce wire invariants in Rust decode, and call shared `#[export] pub fn` domain functions (see [business-logic.md](business-logic.md)) for calculations, state transitions, permissions, limits, scoring, derived state, and validation so all surfaces agree.
