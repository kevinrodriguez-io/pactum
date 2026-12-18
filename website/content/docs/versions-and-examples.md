---
title: Pinned Versions & Examples
description: Exact FFI version pinning policy, workspace crate map, and six complete multi-language reference applications.
section: Reference
order: 15
keywords:
  - pactum pinned versions uniffi 0.31.2 napi 3.16.3
  - rust axum fastapi go asp.net node.js examples
  - swiftui kotlin compose react wasm2 examples
  - pactum workspace crates
---

Verified **2026-12-01** for `pactum` **v0.7.0**. Keep exact `=` pins on FFI and bindgen crates so scaffolding and generated bindings never skew; pure-Rust ecosystem crates use standard SemVer ranges locked by `Cargo.lock`.

## Dependency Pinning Policy

| Component | Pin | Policy | Notes |
|---|---|---|---|
| Rust MSRV | `1.90` | Floor | Workspace minimum |
| `pactum` / `cargo-pactum` | `"0.7"` (`0.7.0`) | SemVer + lock | Contract & CLI crates (`setup_uniffi!` needs zero `thiserror`) |
| `uniffi` | `=0.31.2` | Exact `=` | Shared by Swift, Kotlin, Python, Go, C#, and WASM2 |
| `uniffi-bindgen-go` | `v0.7.1+v0.31.0` | Exact tag | NordSecurity Go generator |
| `uniffi-bindgen-cs` | `v0.11.1+v0.31.0` | Exact tag | NordSecurity C# generator |
| `uniffi-bindgen-react-native` | `0.31.0-8` | Exact | npm CLI `ubrn` (`wasm2` flavor) |
| `@ubjs/core` / `@ubjs/wasm` | `0.31.0-8` | SemVer/lock | Browser WASM2 player |
| `uniffi-runtime-wasm` | `=0.31.0-8` | Exact `=` | `wasm32` allocator via `pactum::setup_uniffi!` |
| `napi` / `napi-derive` / `napi-build` | `=3.16.3` / `=3.7.2` / `=2.7.0` | Exact `=` | Node addon (`"async"` feature needed for async traits/fns) |
| `async-trait` | `"0.1"` | SemVer + lock | Only needed when exporting async foreign traits over UniFFI `=0.31.2` |
| `serde` / `serde_json` | `"1.0"` | SemVer + lock | Wire serialization & JSON codec |
| `rmp-serde` | `"1.3"` | SemVer + lock | MessagePack named maps |
| `pactum-client` | `"0.7.0"` | npm SemVer | Zero-dependency TypeScript HTTP & WebSocket runtime |

## Workspace Crates & Packages

| Package | Role |
|---|---|
| `crates/pactum` | Single-import facade (`Model`, `Error`, `Format`, `setup_uniffi!`, `setup_napi!`) |
| `crates/pactum-syntax` | Shared `syn`/`quote` expansion engine for `Model`, `#[pactum_rule]`, `define_rule!`, and `scope(...)` |
| `crates/pactum-annotations` | Normalizers, composable checks, `CivilDate`, `ValidationContext`, and schemas |
| `crates/pactum-annotations-macros` | `#[derive(Model)]`, `#[pactum_rule]`, `define_rule!` |
| `crates/pactum-core` | MessagePack/JSON codec (`msgpack`/`json` features), envelopes, path AST, catalog, IDL, JSON Schema, OpenAPI 3.1 |
| `crates/pactum-macros` | `#[export]`, `#[describe]`, and `pactum::contract!` |
| `crates/cargo-pactum` | `cargo-pactum` / `pactum` CLI (`init`, `add`, `bindgen`, `skill`, `check`, `idl`, `diff`, `schema`, `ts`, `openapi`) |
| `packages/pactum-client` | Zero-dependency TypeScript HTTP & WebSocket runtime for generated clients |

## Six End-to-End Examples

Every example in the repository is verified by `scripts/verify-examples.sh`:

| Example | Transport | Host Stack | Client Stack |
|---|---|---|---|
| [`examples/peer-chat`](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/peer-chat) | WebSocket | Node.js (NAPI direct JS objects + `validate_direct_message`) + SQLite | Android (Kotlin Compose), iOS (SwiftUI) |
| [`examples/todos`](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/todos) | HTTP | Python FastAPI (`Endpoint`, `route_of`, `/openapi.json`, `SqliteUserStore` async `server` scope) + SQLite | React (WASM2 `features: [uniffi, client]`, live `validate_todo_draft` & `evaluate_todo_urgency`) |
| [`examples/group-chat`](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/group-chat) | HTTP + WebSocket | Rust Axum (`Endpoint`) + SQLite | React (WASM2), Kotlin, SwiftUI |
| [`examples/bookmarks`](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/bookmarks) | HTTP | Go `net/http` (`RouteOf(Endpoint*)`) + SQLite | React (WASM2 + TS destructuring + `#[uniffi::export] bookmark_domain`) |
| [`examples/contacts`](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/contacts) | HTTP + OpenAPI 3.1 | Rust Axum (`Endpoint` + `/openapi.json`) + SQLite | TypeScript (`client-ts` generated `pactum-client` + `client-openapi` zero-WASM consumer) |
| [`examples/kanban`](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/kanban) | HTTP + WebSocket | ASP.NET Core (C# UniFFI `Endpoint` + `kanban-logic` WIP/transition guards) + SQLite | React (WASM2 + WS + live `validate_card_draft` & `allowed_next_columns`) |
