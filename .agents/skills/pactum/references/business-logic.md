# Shared Business Logic (`#[export] pub fn` & `*-logic` Crates)

Pure business logic belongs in Rust alongside—or in a dedicated `*-logic` crate outside—the contract, never duplicated in TypeScript, Swift, Kotlin, Python, Go, or C#. Sharing it guarantees calculations, state transitions, permissions, derived view state, and validation stay identical across every surface.

## Two complementary layers

1. **Declarative contract annotations (`#[norm]`, `#[check]`, `define_rule!`, `#[constraint]`):** Shape, normalize, and validate individual wire payloads and emit JSON Schema / OpenAPI 3.1 metadata automatically.
2. **Any pure business logic (`#[pactum::export] pub fn` outside `pactum::contract!`):** Not just validation — any deterministic rule, calculation, state transition, permission check, derived model, or parser that multiple surfaces must agree on.

## What belongs in shared business logic (not just validation)

1. **Calculations, pricing & quotas:** Quotes, tax/discount math, usage quotas (`wip_remaining`), ranking/urgency scores (`evaluate_todo_urgency` returning an `#[export]` struct).
2. **State machines, workflow queries & permissions:** Valid next states (`allowed_next_columns` returning `Vec<String>`), feature/role eligibility checks, and multi-input transition guards (`validate_card_move`).
3. **Derived state, parsers & formatters:** Extracting mentions (`extract_mentions`), canonical URL domain parsing (`bookmark_domain`), formatting labels or slugs.
4. **Live in-memory model/draft validation:** Zero-serialization draft checks (`pactum::validate_model`) returning structured `FieldIssue` errors.

> **Keep shared logic free of IO crates:** No HTTP clients, sockets, database handles, or `tokio` inside `*-contract` or `*-logic`. For deterministic sync logic, pass state inputs directly (`doing_count: u32`, `today_ymd: &str`). When Rust logic must query host state (DB/RPC/cache), declare a host-implemented trait with `#[pactum::export] pub trait` and `.await` it from `#[pactum::export] pub async fn` — the host drives the future on its own runtime.

## Host-resolved async traits & `async fn`

```rust
use pactum::{export, Error};

#[export]
pub trait BoardStore {
    async fn doing_count(&self, board_id: &str) -> Result<u32, Error>;
}

#[export]
pub async fn can_move_to_doing(
    board_id: &str,
    has_assignee: bool,
    store: &dyn BoardStore,
) -> Result<bool, Error> {
    if !has_assignee {
        return Ok(false);
    }
    Ok(store.doing_count(board_id).await? < 3)
}
```

- Pure Rust `impl BoardStore for MyDb` uses `#[pactum::async_trait]`.
- `cargo pactum check` stays green (`async-trait` is a pure proc-macro crate; `tokio_rt` lives only behind `#[cfg(feature = "napi")]` in NAPI builds).
- Use `#[export(feature = "server")]` to strip server-only functions/traits from client builds, and `cargo pactum bindgen --features server` vs `--features client` for split artifacts.
- Return `Error::host(code, reason)` (maps to `502`/`503`) for infrastructure failures so they stay distinct from `Error::Invalid` (`422`).

## Choosing `#[pactum::export]` vs direct `#[uniffi::export]`

`pactum::setup_uniffi!()` invokes `uniffi::setup_scaffolding!()`, so standard `#[uniffi::export]` attributes work directly in `pactum` crates too. Choose based on your targets:

| Option | Use when | What it handles automatically |
|---|---|---|
| **`#[pactum::export]`** *(recommended)* | Node.js NAPI is in scope, you want `Result<T, Error>` / `FieldIssue` bridging, ergonomic `&str` / `&[T]` / `&T` params, or zero-FFI pure-Rust builds (`feature = "uniffi"` gated) | Generates `#[cfg(feature = "uniffi")] #[uniffi::export]` + `PactumBindError` / `PactumIssue` mapping **and** `#[cfg(feature = "napi")]` (`*_napi`) wrappers |
| **Direct `#[uniffi::export]`** (`#[cfg_attr(feature = "uniffi", ::uniffi::export)]`) | UniFFI-only stacks (Swift, Kotlin, Python, Go, C#, Browser WASM2) or when exporting stateful `uniffi::Object` / custom `uniffi::Error` types | Native UniFFI scaffolding directly; requires manual NAPI forwarders if Node.js also calls it |

## Organizing shared logic

- **Module inside a contract crate (`src/logic.rs`):** Add `pub mod logic; pub use logic::*;` in `src/lib.rs`.
- **Standalone `*-logic` crate:** Put reusable domain rules (`define_rule!`, policy functions, state machines) in a pure-Rust `*-logic` crate with zero FFI dependencies (`pactum` only), then expose `#[export] pub fn` wrappers in the `*-contract` crate. `cargo pactum check` automatically validates both `*-contract` and `*-logic` crates for IO isolation.

## Supported signatures for `#[pactum::export] pub fn`

| Rust parameter / return | UniFFI / WASM2 host signature | NAPI-RS (`*_napi`) |
|---|---|---|
| `&str` | `String` | JS `string` |
| `&[T]` | `Vec<T>` (`Vec<T>` / array) | JS array |
| `&MyStruct` / owned `T` / `Option<T>` | `MyStruct` / `T` / `Option<T>` | JS object / primitive / `null \| undefined` |
| `()` | `()` / `void` | `undefined` |
| `T` (`#[export]` struct/enum or primitive) | `T` | JS object / primitive |
| `FieldIssue` / `Vec<FieldIssue>` | `PactumIssue` / `Vec<PactumIssue>` | JS `{ field, code, reason }` |
| `Result<T, Error>` (or `PactumError`) | `Result<T, PactumBindError>` (throws structured error) | Throws `Error` with JSON `Error` |

```rust
use pactum::{export, validate_model, Error};

/// Pure calculation / quota logic shared by UI badges and server enforcement.
#[export]
pub fn wip_remaining(doing_count: u32) -> u32 {
    3u32.saturating_sub(doing_count)
}

/// State-machine query returning valid next states so UI controls and backend never disagree.
#[export]
pub fn allowed_next_columns(current: &str, has_assignee: bool, doing_count: u32) -> Vec<String> {
    ["todo", "doing", "done"]
        .into_iter()
        .filter(|&target| target != current)
        .filter(|&target| !(current == "todo" && target == "done"))
        .filter(|&target| target != "doing" || (has_assignee && wip_remaining(doing_count) > 0))
        .map(str::to_string)
        .collect()
}

/// Live in-memory model/draft validation returning the same `Error` as wire decode.
#[export]
pub fn validate_todo_draft(
    title: &str,
    priority: &str,
    due_date: Option<String>,
    notes: &str,
) -> Result<CreateTodoBody, Error> {
    validate_model(CreateTodoBody {
        title: title.to_string(),
        priority: priority.to_string(),
        due_date: due_date.filter(|d| !d.trim().is_empty()),
        notes: notes.to_string(),
    })
}
```

Use `Error::invalid(code, reason)` or `Error::field_invalid(field, code, reason)` inside custom `#[export]` functions so clients catch the exact same structured `PactumBindError::Invalid` (`code`, `reason`, `issues`) as `decode_*`.

## Why OpenAPI 3.1 is the only outlier

`#[export] pub fn`, `#[norm]`, and `#[constraint]` compile to native/WASM code for **Rust, Browser WASM2, Swift, Kotlin, Python, Go, C#, and Node.js NAPI**. **OpenAPI 3.1** is a static JSON/YAML specification: it cannot run calculations, state transitions, derived UI helpers, live client-side form validation, or normalizers in the browser. Zero-WASM OpenAPI consumers rely on the server's Rust `decode_*` and `#[export]` business logic functions to execute rules and return structured `422` `{ code, reason, issues }` responses.
