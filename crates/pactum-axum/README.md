# `pactum-axum`

Opt-in Axum 0.8 host adapter for [`pactum`](https://crates.io/crates/pactum) contracts.

> Keep `*-contract` and `*-logic` crates strictly IO-free and framework-free; add `pactum-axum` only to your Axum backend host crate (`cargo pactum check` enforces this).

## Features

- Compile-time typed routing via `PactumRouterExt::pactum_route::<ops::*, _, _>(handler)` (method, path, body, params, query, headers, response, status).
- Cached OpenAPI 3.1 endpoint via `.pactum_openapi("/openapi.json", contract_openapi_json)`.
- Validated extractors: `OpInput`, `OpInputScoped`, `OpInputAsync`, `Pactum`, `PactumScoped`, `PactumAsync`, `PactumPath`, `PactumQuery`, `PactumHeaders`, `NegotiatedFormat`.
- Strict `Content-Type` enforcement (`415 Unsupported Media Type`) and RFC 9110 §12.5.1 JSON / MessagePack `Accept` negotiation.
- Structured `PactumError` mapping (`Invalid` → `422`, `FrameTooLarge` → `413`, `Codec` → `400`, `Host` → `503`).

## Quick Start

```rust
use axum::Router;
use contacts_contract::{contract_openapi_json, ops, ContactView};
use pactum_axum::{OpInput, PactumError, PactumRouterExt};

let router = Router::new()
    .pactum_route::<ops::CreateContact, _, _>(create_contact)
    .pactum_openapi("/openapi.json", contract_openapi_json);
```

Full documentation: <https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/pactum-axum.md> · [API Reference (`docs.rs`)](https://docs.rs/pactum-axum) · [Runnable example](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/contacts/backend-axum).

## License

Apache-2.0
