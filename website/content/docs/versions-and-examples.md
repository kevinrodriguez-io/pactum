---
title: Pinned Versions & Examples
description: Exact BoltFFI version pinning policy, workspace crate map, and six complete multi-language reference applications.
section: Reference
order: 15
keywords:
  - pactum pinned versions boltffi 0.33.2
  - rust axum fastapi asp.net node.js wasm examples
  - swiftui kotlin compose react boltffi wasm examples
  - pactum workspace crates
---

Verified **2026-12-29** for `pactum` **v0.7.0**. Keep exact `=` pins on BoltFFI crates, CLI, and runtime so scaffolding and generated bindings never skew; pure-Rust ecosystem crates use standard SemVer ranges locked by `Cargo.lock`.

## Dependency Pinning Policy

| Component | Pin | Policy | Notes |
|---|---|---|---|
| Rust MSRV | `1.90` | Floor | Workspace minimum |
| `pactum` / `cargo-pactum` | `"0.7"` (`0.7.0`) | SemVer + lock | Contract & CLI crates (`setup_boltffi!` needs zero `thiserror`) |
| `boltffi` | `=0.33.2` | Exact `=` | Shared by Swift, Kotlin, Java, C#, Python, Browser WASM, and Node.js WASM |
| `boltffi_cli` (`boltffi`) | `0.33.2` | Exact | Single bindgen & pack CLI for all BoltFFI targets |
| `@boltffi/runtime` | `0.33.2` | Exact | npm runtime shared by Browser and Node.js WASM packages |
| `async-trait` | `"0.1"` | SemVer + lock | Only needed when exporting async callback traits |
| `serde` / `serde_json` | `"1.0"` | SemVer + lock | Wire serialization & JSON codec |
| `rmp-serde` | `"1.3"` | SemVer + lock | MessagePack named maps |
| `pactum-client` | `"0.7.0"` | npm SemVer | Zero-dependency TypeScript HTTP & WebSocket runtime |

## Workspace Crates & Packages

| Package | Role |
|---|---|
| `crates/pactum` | Single-import facade (`Model`, `Error`, `Format`, `Operation`, `setup_boltffi!`) |
| `crates/pactum-axum` | Opt-in Axum 0.8 host adapter (`pactum_route`, `OpInput`, `PactumError`) |
| `crates/pactum-syntax` | Shared `syn`/`quote` expansion engine for `Model`, `#[pactum_rule]`, `define_rule!`, and `scope(...)` |
| `crates/pactum-annotations` | Normalizers, composable checks, `CivilDate`, `ValidationContext`, and schemas |
| `crates/pactum-annotations-macros` | `#[derive(Model)]`, `#[pactum_rule]`, `define_rule!` |
| `crates/pactum-core` | MessagePack/JSON codec (`msgpack`/`json` features), envelopes, path AST, catalog, IDL, JSON Schema, OpenAPI 3.1 |
| `crates/pactum-macros` | `#[export]`, `#[describe]`, and `pactum::contract!` |
| `crates/cargo-pactum` | `cargo-pactum` / `pactum` CLI (`init`, `add`, `bindgen`, `skill`, `check`, `doctor`, `dev`, `idl`, `diff`, `schema`, `ts`, `openapi`) |
| `packages/pactum-client` | Zero-dependency TypeScript HTTP & WebSocket runtime for generated clients |

## Six End-to-End Examples

Every example in the repository is verified by `scripts/verify-examples.sh`:

| Example | Transport | Host Stack | Client Stack |
|---|---|---|---|
| [`examples/peer-chat`](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/peer-chat) | WebSocket | Node.js (BoltFFI WASM + `validate_direct_message` / `extract_mentions`) + SQLite | Android (Kotlin Compose, direct JNI), iOS (SwiftUI) |
| [`examples/todos`](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/todos) | HTTP | Python FastAPI (BoltFFI C-extension wheel, `Endpoint`, `route_of`, `/openapi.json`, `SqliteUserStore` async `server` scope) + SQLite | React (BoltFFI WASM `--features client`, live `validate_todo_draft` & `evaluate_todo_urgency`) |
| [`examples/group-chat`](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/group-chat) | HTTP + WebSocket | Rust Axum (`Endpoint`) + SQLite | React (BoltFFI WASM), Kotlin, SwiftUI |
| [`examples/bookmarks`](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/bookmarks) | HTTP | Node.js (BoltFFI WASM, shared with React, `Endpoint` + `/openapi.json`) + SQLite | React (BoltFFI WASM + `#[boltffi::export] bookmark_domain`) |
| [`examples/contacts`](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/contacts) | HTTP + OpenAPI 3.1 | Rust Axum (`Endpoint` + `/openapi.json`) + SQLite | TypeScript (`client-ts` generated `pactum-client` + `client-openapi` zero-WASM consumer) |
| [`examples/kanban`](https://github.com/kevinrodriguez-io/pactum/tree/main/examples/kanban) | HTTP + WebSocket | ASP.NET Core (C# BoltFFI `Endpoint` + `kanban-logic` WIP/transition guards) + SQLite | React (BoltFFI WASM + WS + live `validate_card_draft` & `allowed_next_columns`) |
