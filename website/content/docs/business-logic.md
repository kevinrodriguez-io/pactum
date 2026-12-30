---
title: Shared Business Logic
description: Export pure calculations, state machines, permissions, derived view state, parsers, and draft validation from Rust to every client and server surface.
section: Core Concepts
order: 6
keywords:
  - share business logic rust frontend backend
  - share state machine swift kotlin typescript python
  - pactum export vs boltffi export
  - rust pure domain logic crate
  - live draft validation validate_model
---

Contracts define what crosses the wire. **Business logic outside `pactum::contract!`** lets every surface (web, iOS, Android, desktop, CLI, and backend hosts) share any deterministic pure business logic without duplicating and drifting logic in TypeScript, Swift, Kotlin, Java, Python, or C#.

## Two Complementary Layers

1. **Declarative contract annotations (`#[norm]`, `#[check]`, `define_rule!`, `#[constraint]`):** Shape, normalize, and validate individual wire payloads and emit JSON Schema / OpenAPI 3.1 metadata automatically.
2. **Pure business logic (`#[pactum::export] pub fn` outside `pactum::contract!`):** Any deterministic rule, calculation, state transition, permission check, derived model, or parser that multiple surfaces must agree on.

## What Belongs in Shared Business Logic

- **Calculations, pricing & quotas:** Quotes, tax/discount math, usage quotas (`wip_remaining`), ranking/urgency scores (`evaluate_todo_urgency` returning an `#[export]` struct).
- **State machines, workflow queries & permissions:** Valid next states (`allowed_next_columns` returning `Vec<String>`), feature/role eligibility checks, and multi-input transition guards (`validate_card_move`).
- **Derived state, parsers & formatters:** Extracting mentions (`extract_mentions`), canonical URL domain parsing (`bookmark_domain`), formatting labels or slugs.
- **Live in-memory draft validation:** Zero-serialization form validation (`pactum::validate_model`) returning the exact same structured `FieldIssue` errors as wire decode.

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

/// Live in-memory form/draft validation (no byte serialization overhead).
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

## Organizing Shared Logic

- **Module inside a contract crate (`src/logic.rs`):** Add `pub mod logic; pub use logic::*;` in `src/lib.rs` (see `examples/todos` and `examples/peer-chat`).
- **Standalone `*-logic` crate:** Put reusable domain rules (`define_rule!`, policy functions, state machines) in a pure FFI-free `*-logic` crate depending only on `pactum`, then expose thin `#[export] pub fn` wrappers in `*-contract` (see `examples/kanban/logic`). `cargo pactum check` validates both `*-contract` and `*-logic` crates automatically.

## Choosing `#[pactum::export]` vs Direct `#[boltffi::export]`

`pactum::setup_boltffi!()` invokes `::boltffi::scaffolding!()`, so standard `#[boltffi::export]` works directly alongside `pactum` too:

| Option | Use when | What it handles automatically |
|---|---|---|
| **`#[pactum::export]`** *(recommended)* | You want `Result<T, Error>` / `FieldIssue` bridging, ergonomic `&str`/`&[T]`/`&T` params, host-resolved async traits, or `feature = "boltffi"` gating | Generates `#[cfg(feature = "boltffi")] #[::boltffi::export]` + `PactumBindError`/`PactumIssue` mapping across Swift, Kotlin, Java, C#, Python, Browser WASM, and Node.js WASM |
| **Direct `#[boltffi::export]`** (`#[cfg_attr(feature = "boltffi", ::boltffi::export)]`) | Pure functions without `pactum::Error` or stateful BoltFFI exported objects | Native BoltFFI scaffolding directly |

## Supported Signatures for `#[pactum::export] pub fn`

| Rust parameter / return | BoltFFI host signature (Swift / Kotlin / Java / C# / Python / WASM TS) | Crossing behavior |
|---|---|---|
| `&str` | `String` / `string` / `str` | **Zero-alloc borrow** on sync fns (owned `String` on `async fn`) |
| `&[u8]` / primitive `&[T]` | `Data` / `ByteArray` / `Uint8Array` / `bytes` / typed slice | **Zero-alloc borrow** via `Bytes` / `DirectSlice<T>` on sync fns |
| `&[NonPrimitive]` / `Vec<T>` | `[T]` / `List<T>` / `T[]` / `Array<T>` / `Sequence[T]` | Direct blit for `Copy` records (`DirectVec`), compact binary wire for complex records |
| `&MyStruct` / owned `T` / `Option<T>` | `MyStruct` / `T` / nullable (`T?` / `T \| null` / `T \| None`) | Direct C-ABI / packed passing for `Copy` records and C-style enums |
| `()` | `()` / `void` / `Unit` / `None` | Zero overhead |
| `T` (`#[export]` struct/enum or primitive) | `T` | Direct for primitives, `Copy` records, and C-style enums |
| `FieldIssue` / `Vec<FieldIssue>` | `PactumIssue` / list of `PactumIssue` | Structured error issue bridging |
| `Result<T, Error>` | `Result<T, PactumBindError>` (throws typed `PactumBindError` / `PactumBindErrorException`) | Typed FFI exception with `code`, `reason`, `issues` |

## BoltFFI Performance Best Practices

- **Validate models directly in memory with `validate_<model>_host`:** Every non-unit `#[pactum::export]` struct and enum emits `validate_<snake>`, `validate_<snake>_with`, and `validate_<snake>_host`. Call `validate_<model>_host(value)` when you need normalized, validated data in memory with zero JSON/MessagePack serialization.
- **Take `&str` and primitive `&[T]` on sync exports:** Synchronous `#[pactum::export] pub fn` keeps `&str`, `&[u8]`, and primitive `&[T]` (`bool`, `i8..i64`, `u16..u64`, `isize`, `usize`, `f32`, `f64`) borrowed across BoltFFI so Native targets skip Rust heap allocations. (`async fn` exports lower borrowed parameters to owned types automatically because Rust futures must hold them across `.await`.)
- **Derive `Copy` on primitive-only structs:** Fixed-layout structs containing only primitives and C-style enums cross directly by value and via `DirectVec` without wire encoding.
- **Batch hot list computations:** When rendering or scoring large lists, export one function accepting a collection (`Vec<Item>` or `&[T]`) instead of calling across FFI once per element. See [Client Tracks](/docs/clients) for browser/Node buffer and UI memoization practices.
