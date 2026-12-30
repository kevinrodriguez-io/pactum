# Shared Business Logic (`#[export] pub fn` & `*-logic` Crates)

Pure business logic belongs in Rust alongside (or in a dedicated `*-logic` crate outside) the contract, never duplicated in TypeScript, Swift, Kotlin, Java, Python, or C#. Sharing it guarantees calculations, state transitions, permissions, derived view state, and validation stay identical across every surface.

## Two complementary layers

1. **Declarative contract annotations (`#[norm]`, `#[check]`, `define_rule!`, `#[constraint]`):** Shape, normalize, and validate individual wire payloads and emit JSON Schema / OpenAPI 3.1 metadata automatically.
2. **Any pure business logic (`#[pactum::export] pub fn` outside `pactum::contract!`):** Not just validation: any deterministic rule, calculation, state transition, permission check, derived model, or parser that multiple surfaces must agree on.

## What belongs in shared business logic (not just validation)

1. **Calculations, pricing & quotas:** Quotes, tax/discount math, usage quotas (`wip_remaining`), ranking/urgency scores (`evaluate_todo_urgency` returning an `#[export]` struct).
2. **State machines, workflow queries & permissions:** Valid next states (`allowed_next_columns` returning `Vec<String>`), feature/role eligibility checks, and multi-input transition guards (`validate_card_move`).
3. **Derived state, parsers & formatters:** Extracting mentions (`extract_mentions`), canonical URL domain parsing (`bookmark_domain`), formatting labels or slugs.
4. **Live in-memory model/draft validation:** Zero-serialization draft checks (`pactum::validate_model`) returning structured `FieldIssue` errors.

> **Keep shared logic free of IO crates:** No HTTP clients, sockets, database handles, or `tokio` inside `*-contract` or `*-logic`. For deterministic sync logic, pass state inputs directly (`doing_count: u32`, `today_ymd: &str`). When Rust logic must query host state (DB/RPC/cache), declare a host-implemented trait with `#[pactum::export] pub trait` and `.await` it from `#[pactum::export] pub async fn`; the host drives the future on its own runtime.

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
- `cargo pactum check` stays green (`async-trait` is a pure proc-macro crate and `boltffi` pulls zero async runtimes or IO crates).
- Use `#[export(feature = "server")]` to strip server-only functions/traits from client builds, and `cargo pactum bindgen --features server` vs `--features client` for split artifacts.
- Return `Error::host(code, reason)` (maps to `502`/`503`) for infrastructure failures so they stay distinct from `Error::Invalid` (`422`).
- Note for Python hosts: BoltFFI `0.33.2` CPython callback trait methods must be synchronous (`def doing_count(self, board_id: str) -> tuple[bool, int | PactumBindError]`), even though the top-level Rust `async fn` is awaited via `asyncio`.

## Choosing `#[pactum::export]` vs direct `#[boltffi::export]`

`pactum::setup_boltffi!()` invokes `::boltffi::scaffolding!()`, so standard `#[boltffi::export]` attributes work directly in `pactum` crates too. Choose based on your needs:

| Option | Use when | What it handles automatically |
|---|---|---|
| **`#[pactum::export]`** *(recommended)* | You want `Result<T, Error>` / `FieldIssue` bridging, ergonomic `&str` / `&[T]` / `&T` params, host-resolved async traits, or zero-FFI pure-Rust builds (`feature = "boltffi"` gated) | Generates `#[cfg(feature = "boltffi")] #[::boltffi::export]` + `PactumBindError` / `PactumIssue` mapping across Swift, Kotlin, Java, C#, Python, Browser WASM, and Node.js WASM |
| **Direct `#[boltffi::export]`** (`#[cfg_attr(feature = "boltffi", ::boltffi::export)]`) | Pure functions without `pactum::Error` or stateful BoltFFI exported structs/objects | Native BoltFFI scaffolding directly |

## Organizing shared logic

- **Module inside a contract crate (`src/logic.rs`):** Add `pub mod logic; pub use logic::*;` in `src/lib.rs`.
- **Standalone `*-logic` crate:** Put reusable domain rules (`define_rule!`, policy functions, state machines) in a pure-Rust `*-logic` crate with zero FFI dependencies (`pactum` only), then expose `#[export] pub fn` wrappers in the `*-contract` crate. `cargo pactum check` automatically validates both `*-contract` and `*-logic` crates for IO isolation.

## Supported signatures for `#[pactum::export] pub fn`

| Rust parameter / return | BoltFFI host signature (Swift / Kotlin / Java / C# / Python / WASM TS) | Crossing behavior |
|---|---|---|
| `&str` | `String` / `string` / `str` | **Zero-alloc borrow** on sync fns (owned `String` on `async fn`) |
| `&[u8]` / primitive `&[T]` | `Data` / `ByteArray` / `Uint8Array` / `bytes` / typed slice | **Zero-alloc borrow** via `Bytes` / `DirectSlice<T>` on sync fns |
| `&[NonPrimitive]` / `Vec<T>` | `[T]` / `List<T>` / `T[]` / `Array<T>` / `Sequence[T]` | Direct blit for `Copy` records (`DirectVec`), compact binary wire for complex records |
| `&MyStruct` / owned `T` / `Option<T>` | `MyStruct` / `T` / nullable (`T?` / `T \| null` / `T \| None`) | Direct C-ABI / packed passing for `Copy` records and C-style enums |
| `()` | `()` / `void` / `Unit` / `None` | Zero overhead |
| `T` (`#[export]` struct/enum or primitive) | `T` | Direct for primitives, `Copy` records, and C-style enums |
| `FieldIssue` / `Vec<FieldIssue>` | `PactumIssue` / list of `PactumIssue` | Structured error issue bridging |
| `Result<T, Error>` (or `PactumError`) | `Result<T, PactumBindError>` (throws typed `PactumBindError` / `PactumBindErrorException`) | Typed FFI exception with `code`, `reason`, `issues` |

## BoltFFI Performance Best Practices for Shared Logic

- **Use generated `validate_<model>_host(value)` for direct in-memory validation:** Every non-unit `#[pactum::export]` struct and enum automatically generates `validate_<snake>`, `validate_<snake>_with`, and `validate_<snake>_host` alongside `encode_*` / `decode_*`. Use `validate_<model>_host` when you want normalized/validated models in memory without serializing to JSON or MessagePack.
- **Prefer borrowed `&str` and primitive `&[T]` on sync functions:** Synchronous `#[pactum::export] pub fn` preserves `&str`, `&[u8]`, and primitive `&[T]` (`bool`, `i8..i64`, `u16..u64`, `isize`, `usize`, `f32`, `f64`) directly in the BoltFFI wrapper so Native hosts avoid allocating a Rust `String` or `Vec<T>`.
- **Derive `Copy` on primitive-only structs:** Structs with only fixed-width primitives and C-style enums (e.g. `TodoUrgency`, `OkView`, `MessageAck`) cross via direct memory blitting with zero wire encoding — including in `Vec<T>`.
- **Batch collection work into one FFI call:** If a screen or server job evaluates rules over hundreds of items, export one batch function taking `Vec<Item>` / `&[T]` instead of crossing FFI inside a per-item loop. See [client-boltffi.md](client-boltffi.md) for host/client buffer and memoization rules.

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

`#[export] pub fn`, `#[norm]`, and `#[constraint]` compile to native/WASM code for **Rust, Browser WASM, Node.js WASM, Swift, Kotlin, Java, Python, and C#**. **OpenAPI 3.1** is a static JSON/YAML specification: it cannot run calculations, state transitions, derived UI helpers, live client-side form validation, or normalizers in the browser. Zero-WASM OpenAPI consumers rely on the server's Rust `decode_*` and `#[export]` business logic functions to execute rules and return structured `422` `{ code, reason, issues }` responses.
