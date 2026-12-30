---
title: Scoped & Async Validation
description: Declare host-resolved async interfaces and split server/client validation scopes while keeping contract crates 100% IO-free and Tokio-free.
section: Core Concepts
order: 7
keywords:
  - host-resolved async validation rust
  - server client scoped validation rust
  - boltffi async callback trait without tokio
  - database uniqueness check rust contract
  - split isomorphic client server bindings
---

Contracts remain 100% pure and IO-free (zero Tokio, HTTP, or database drivers), while letting hosts supply async side-effect resolvers (DB uniqueness checks, policy/permission lookups) and cleanly separating server-only from client-only rules.

## 1. Declare a Host Resolver Trait & Scoped Model

Annotate a trait with `#[export]` (or `#[export(feature = "server")]` to strip it from client builds). Each `async fn` runs on the caller's executor (`asyncio`, Swift `async/await`, Kotlin coroutines, JS `Promise`, Tokio, or a zero-dep Rust poller):

```rust
use serde::{Deserialize, Serialize};
use pactum::{export, Model};

#[export(feature = "server")]
pub trait UserStore {
    async fn email_available(&self, email: &str) -> Result<bool, pactum::Error>;
}

#[export(
    scope(server, resolver = UserStore, feature = "server"),
    scope(client, feature = "client")
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserBody {
    #[norm(trim, lowercase)]
    #[check(
        email,
        resolve(server::email_available, code = "EMAIL_TAKEN", reason = "an account with this email already exists")
    )]
    pub email: String,
    #[norm(trim)]
    #[check(string(min = 1, max = 80), client(string(min = 2)))]
    pub display_name: String,
}
```

You can also export standalone host-resolved async domain functions:

```rust
#[export]
pub trait BoardStore {
    async fn doing_count(&self, board_id: &str) -> Result<u32, pactum::Error>;
}

#[export]
pub async fn can_move_to_doing(
    board_id: &str,
    has_assignee: bool,
    store: &dyn BoardStore,
) -> Result<bool, pactum::Error> {
    if !has_assignee {
        return Ok(false);
    }
    Ok(store.doing_count(board_id).await? < 3)
}
```

## 2. Execution & Error Semantics

- **Sync before async:** All synchronous checks on a field run first. If a field already has a synchronous error, its async check is skipped unless `always = true` is set.
- **Validation vs Infrastructure errors:**
  - Domain validation failures aggregate across fields into `Error::Invalid { code, reason, issues }` (`422 Unprocessable Entity`).
  - Host IO, database, or network exceptions short-circuit immediately as `Error::Host { code, reason }` (`502`/`503`, mapped to `PactumBindError::Host` over BoltFFI).
- **Custom scopes:** Use `scope(name, resolver = ..., feature = "...", scope_type = MyScope)` (defaults to generating `{Model}{Scope}Scope`).
- **Async rules & constraints:** `#[pactum_rule(code = "...")]` supports `pub async fn`, and `#[constraint(async_with(fn_expr), ...)]` / `#[constraint(resolve(server::method), ...)]` support cross-field async invariants.

## 3. Host Adapters (Zero Boilerplate)

- **Python FastAPI (`examples/todos`):** Pass a duck-typed `SqliteUserStore` object (`def email_available(self, email: str) -> tuple[bool, bool | contract.PactumBindError]`) into `await contract.decode_create_user_body_server_async_host(raw, FORMAT, USER_STORE)` via BoltFFI's compiled CPython C-extension wheel.
- **Rust Axum:** Implement `#[pactum::async_trait] impl UserStore for AppDb` and call `decode_create_user_body_server_async(&bytes, Format::Json, &db).await`.
- **Node.js & Browser (BoltFFI WASM):** Pass a JS object implementing the callback interface (`async` or sync methods); rejecting Promises surface cleanly as `PactumBindErrorException` (`tag: "Host"`).

## 4. Split Builds for Isomorphic Targets

When targeting languages that run on both client and server (Rust, TS/JS, Swift, Kotlin, Java, Python, C#), choose between two modes:

- **Mode A (Single shared binding package):** Omit `feature = "..."` on `scope(server, ...)` / `scope(client, ...)`. Client code calls `encode_*` or `validate_*_client` without stubbing server traits; server code implements server resolver traits and calls `decode_*_server_async`.
- **Mode B (Stripped per-surface artifacts):** Gate scopes with `feature = "server"` and `feature = "client"`, then build separately:

```bash
cargo pactum bindgen --lang python --features server --out backend/generated
cargo pactum bindgen --lang wasm   --features client --out frontend/src/generated --release
cargo pactum bindgen --lang kotlin --features client --out android/app/src/main/java
```

Passing `--features client` guarantees client `.wasm` and mobile bundles never compile server traits or schemas.
