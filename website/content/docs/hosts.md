---
title: Backend Hosts & Typed Routing
description: Bind HTTP and WebSocket routes idiomatically in Rust, Python, Go, C#, and Node.js using Endpoint, route_of, and PactumPathStyle.
section: Hosts & Clients
order: 10
keywords:
  - typed route descriptors rust axum
  - python fastapi rust uniffi integration
  - go net/http rust uniffi bindings
  - c# asp.net core rust uniffi
  - node.js napi-rs direct js objects
  - traversal-safe format_path route_with
---

After decoding a request or frame, the host matches the native Rust / UniFFI / NAPI value with its own control flow, authentication, and database client. Rust never routes, dispatches, or touches IO.

## Typed HTTP Route Descriptors

Declare passive route metadata directly in `pactum::contract!`:

```rust
pactum::contract! {
    name: "todos",
    operations: [
        list_users() -> UserListView @ GET "/api/users" = 200,
        create_user(CreateUserBody) -> UserView @ POST "/api/users" = 201 errors [409],
        read_file() -> FileView @ GET "/files/{*filepath}" = 200 params FileParams query FileQuery headers AuthHeaders errors [404],
    ],
    models: [CreateUserBody, UserView, UserListView, FileView, ErrorView],
}
```

`contract!` validates route templates at compile time (rejecting duplicate param names, mid-path wildcards, digit-leading param names, `.`/`..` static segments, and metacharacters) and emits:

- `route_of(Endpoint)` -> `PactumRoute { name, method, path, pattern, status, colon_path, segments }`
- `route_with(Endpoint, PactumPathStyle)` / `Endpoint::*.path_with(PathStyle)` supporting all 7 framework styles:
  - `Brace`: `/{id}`, `/{rest}` (OpenAPI 3.1)
  - `BraceStar`: `/{id}`, `/{*rest}` (Axum)
  - `BraceDots`: `/{id}`, `/{rest...}` (Go 1.22+ `net/http`)
  - `BracePath`: `/{id}`, `/{rest:path}` (FastAPI / Starlette)
  - `ColonStar`: `/:id`, `/*rest` (Express 5 / Gin)
  - `ColonWildcard`: `/:id`, `/*` (Fastify / Hono / Echo)
  - `Angle`: `/<id>`, `/<path:rest>` (Flask / Werkzeug)
- `segments` (`Static` | `Param` | `Wildcard`) AST escape hatch for custom routers.
- `format_path(Endpoint, args)`: percent-encoded, path-traversal-safe URL formatter.

## Rust (Axum + `pactum-axum`)

Add the opt-in `pactum-axum` crate to your Axum host (never to `*-contract` or `*-logic` crates) for compile-time typed routes (`ops::*`), strict `Content-Type` enforcement (`415` on `text/plain`/missing), RFC 9110 JSON/MessagePack content negotiation, validated extractors (`OpInput`, `OpInputScoped`, `OpInputAsync`, `Pactum`, `PactumScoped`, `PactumAsync`, `PactumPath`, `PactumQuery`, `PactumHeaders`), per-route response frame limits (`pactum_route_with_max_frame_bytes`), and automatic `400`/`413`/`415`/`422`/`503` `PactumError` responses:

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

async fn create_contact(
    State(app): State<App>,
    OpInput { body: input, .. }: OpInput<ops::CreateContact>,
) -> Result<ContactView, PactumError> {
    // Method, path, body type, response type, and 201 status are enforced at compile time.
    Ok(app.insert_contact(input)?)
}
```

You can also bind routes manually with `Endpoint::*.path()` and `Endpoint::*.route()` when using another Rust web framework.

## Python (FastAPI & Flask)

```python
r = contract.route_of(contract.Endpoint.CREATE_USER)

@app.api_route(r.path, methods=[r.method], status_code=r.status)
async def create_user(request: Request):
    body = await contract.decode_create_user_body_server_async_host(
        await request.body(), FORMAT, USER_STORE
    )
    ...

# Explicit wildcard style for FastAPI (`/{filepath:path}`) or Flask (`/<path:filepath>`)
rf = contract.route_with(contract.Endpoint.READ_FILE, contract.PactumPathStyle.BRACE_PATH)
```

## Go (`net/http`, Gin, Echo)

```go
mux := http.NewServeMux()
mux.HandleFunc(contract.RouteOf(contract.EndpointListBookmarks).Pattern, server.List)     // "GET /api/bookmarks"
mux.HandleFunc(contract.RouteOf(contract.EndpointCreateBookmark).Pattern, server.Create) // "POST /api/bookmarks"
// Colon-style frameworks (Gin/Echo) use .ColonPath; Hono/Fastify use PactumPathStyle.COLON_WILDCARD
```

## C# (ASP.NET Core + UniFFI)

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
        var err = KanbanContractMethods.EncodeErrorViewHost(
            new ErrorView(invalid.@code, invalid.@reason),
            HostFormat.Json
        );
        return Results.Bytes(err, "application/json", statusCode: StatusCodes.Status422UnprocessableEntity);
    }
    var card = db.CreateCard(body);
    return Results.Bytes(
        KanbanContractMethods.EncodeCardViewHost(card, HostFormat.Json),
        "application/json",
        statusCode: createRoute.Status
    );
});
```

## Node.js (`pactum::setup_napi!()`)

Direct JavaScript objects without manual `JSON.parse` or `#[napi(object)]` mirror structs, paired with generated TypeScript declarations from `cargo pactum typescript`:

```ts
import type { PeerCommand, PeerServerFrame } from "./contract.generated.js";

const catalog = contract.peerCommandCatalog();
const command: PeerCommand = contract.decodePeerCommand(payload, "json");
const outBytes = contract.encodePeerServerFrame(frame, "json");
```

## WebSocket Host Loop (Rust)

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

> **Error status mapping:** Map `Error::Invalid` (`PactumBindError::Invalid`) to `422 Unprocessable Entity`, and `Error::Host` (`PactumBindError::Host`) to `502`/`503`.
