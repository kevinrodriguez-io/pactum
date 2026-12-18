---
title: Shared Business Logic
description: Export pure calculations, state machines, permissions, derived view state, parsers, and draft validation from Rust to every client and server surface.
section: Core Concepts
order: 6
keywords:
  - share business logic rust frontend backend
  - share state machine swift kotlin typescript python
  - pactum export vs uniffi export
  - rust pure domain logic crate
  - live draft validation validate_model
---

Contracts define what crosses the wire. **Business logic outside `pactum::contract!`** lets every surface (web, iOS, Android, desktop, CLI, and backend hosts) share any deterministic pure business logic without duplicating and drifting logic in TypeScript, Swift, Kotlin, Python, Go, or C#.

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

## Choosing `#[pactum::export]` vs Direct `#[uniffi::export]`

`pactum::setup_uniffi!()` invokes `uniffi::setup_scaffolding!()`, so standard `#[uniffi::export]` works directly alongside `pactum` too:

| Option | Use when | What it handles automatically |
|---|---|---|
| **`#[pactum::export]`** *(recommended)* | Node.js NAPI is in scope, you want `Result<T, Error>` / `FieldIssue` bridging, ergonomic `&str`/`&[T]`/`&T` params, or `feature = "uniffi"` gating | Generates `#[cfg(feature = "uniffi")] #[uniffi::export]` + `PactumBindError`/`PactumIssue` mapping **and** `#[cfg(feature = "napi")]` (`*_napi`) wrappers |
| **Direct `#[uniffi::export]`** (`#[cfg_attr(feature = "uniffi", ::uniffi::export)]`) | UniFFI-only stacks (Swift, Kotlin, Python, Go, C#, Browser WASM2) or stateful `uniffi::Object` / custom `uniffi::Error` types | Native UniFFI scaffolding directly; requires manual NAPI forwarders if Node.js also calls it |

## Supported Signatures for `#[pactum::export] pub fn`

| Rust parameter / return | UniFFI / WASM2 host signature | NAPI-RS (`*_napi`) |
|---|---|---|
| `&str` | `String` | JS `string` |
| `&[T]` | `Vec<T>` / array | JS array |
| `&MyStruct` / owned `T` / `Option<T>` | `MyStruct` / `T` / `Option<T>` | JS object / primitive / `null \| undefined` |
| `()` | `()` / `void` | `undefined` |
| `T` (`#[export]` struct/enum or primitive) | `T` | JS object / primitive |
| `FieldIssue` / `Vec<FieldIssue>` | `PactumIssue` / `Vec<PactumIssue>` | JS `{ field, code, reason }` |
| `Result<T, Error>` | `Result<T, PactumBindError>` | Throws `Error` with JSON `Error` |
