---
title: Overview & Architecture
description: Transport-free Rust contracts, shared pure business logic, dual-format codecs, typed routes, and schemas across nine targets.
section: Start
order: 1
keywords:
  - pactum architecture
  - transport-free rust contracts
  - shared pure business logic rust
  - zero-io rust crate
  - polyglot rust codecs boltffi wasm
---

**pactum** lets you define wire models, normalization pipelines, validation rules, HTTP/WebSocket contracts, and shared pure business logic once in a zero-IO Rust crate, then share identical codecs, schemas, typed route metadata, and domain behavior across **Rust, C#, Python, Java, Node.js, Swift, Kotlin, WebAssembly, and OpenAPI 3.1** via BoltFFI.

## Three-Layer Architecture

pactum separates domain truth from transport and runtime infrastructure:

1. **Rust contract & logic crates (`*-contract`, `*-logic`):** Own data shapes, composable Zod-style rules (`define_rule!`, `#[norm]`, `#[check]`, `#[constraint]`), shared pure business logic (`#[pactum::export] pub fn` or direct `#[boltffi::export]` for pricing/scoring calculations, state machines, permission checks, derived view state, parsers, and `pactum::validate_model`), MessagePack/JSON codecs, typed `Endpoint` descriptors, IDL snapshots, JSON Schema (Draft 2020-12), OpenAPI 3.1, TypeScript declarations/clients, and RPC agent tool catalogs.
2. **Backend host (Rust, C#, Python, Java, Node.js):** Owns web frameworks, WebSocket servers, routing, authentication, and databases while executing the exact same Rust contracts and business logic.
3. **Client apps (Browser & Node.js WASM, Swift, Kotlin, Java, TypeScript `pactum-client`, OpenAPI 3.1):** Compute quotes and scores, query valid transitions and derived UI state, validate drafts before leaving the device, and encode/decode payloads via BoltFFI, or consume generated TypeScript clients or `/openapi.json` with zero WASM overhead.

> **Hard boundary:** Contract and logic crates (`*-contract`, `*-logic`) contain **zero** HTTP routers, WebSocket servers, database drivers, async runtimes, `std::{fs,net,process,env}` or `std::os::*` IO calls, compile-time `include*!` file embeds, `trait Controller`, `fn dispatch`, or `fn/mod ws_channel` definitions. This boundary is enforced automatically by `cargo pactum check` across default and optional feature dependency trees plus `syn` AST inspection.

## Target Compatibility Matrix

> **Legend:** ✅ Supported natively · ⚠️ Server-side only · ❌ Not executable (static spec outlier)

| Target | Codecs (`JSON` & `MsgPack`) | Typed `Endpoint` Routes | `#[norm]` & `#[constraint]` | `#[pactum::export] fn` | Scoped & Async (`trait` / `resolve`) | Direct `#[boltffi::export]` |
|---|---|---|---|---|---|---|
| **Rust** (`rlib`) | ✅ Both | ✅ `Endpoint` | ✅ Auto | ✅ Native | ✅ Native (`#[async_trait]`) | ✅ Native |
| **Browser / React** (`BoltFFI WASM`) | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`Promise`) | ✅ Native |
| **Node.js** (`BoltFFI WASM`) | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`Promise`) | ✅ Native |
| **Swift** (`iOS / macOS`) | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`async throws`) | ✅ Native |
| **Kotlin** (`Android / JVM`) | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`suspend`, direct JNI) | ✅ Native |
| **Java** (`JVM`) | ✅ Both | ✅ `routeOf` / `formatPath` | ✅ Auto | ✅ Auto | ✅ Native (`CompletableFuture`) | ✅ Native |
| **Python** (`CPython C-ext`) | ✅ Both | ✅ `route_of` | ✅ Auto | ✅ Auto | ✅ Native (`asyncio` + sync callbacks) | ✅ Native |
| **C#** (`.NET`) | ✅ Both | ✅ `RouteOf` | ✅ Auto | ✅ Auto | ✅ Native (`Task<T>`) | ✅ Native |
| **OpenAPI 3.1** *(static spec)* | ⚠️ JSON only | ✅ `paths` + `operationId` | ⚠️ Server-side (`422`) | ❌ Not executable | ⚠️ Server-side (`422` + `scope`) | ❌ Not executable |

> **Why OpenAPI 3.1 is the only outlier:** OpenAPI 3.1 is a static JSON/YAML specification rather than an executable runtime. Zero-WASM OpenAPI clients cannot run `#[norm]` normalizers, `#[constraint]` expressions, or `#[export] pub fn` business logic in the browser; they rely on the server's Rust `decode_*` and shared logic pass, handling structured `422` `{ code, reason, issues }` responses.

## Next Steps

- [Quick Start & Setup](/docs/getting-started): install `cargo-pactum`, scaffold a workspace, and define your first contract.
- [Docs for Coding Agents](/docs/for-agents): install the embedded skill and inspect machine-readable endpoints (`/llms.txt`, `/skill.md`, `/docs/*.md`).
- [Models, Rules & Validation](/docs/annotations): explore `define_rule!`, `#[norm]`, `#[check]`, and `#[constraint]`.
- [Shared Business Logic](/docs/business-logic): share calculations, state machines, and draft validation across all surfaces.
- [Testing in Rust](/docs/testing): test wire round-trips, `FieldIssue` wire keys, pure logic, async resolvers, and schema snapshots offline with `cargo test`.
