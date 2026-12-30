---
title: Why pactum & Comparisons
description: How pactum eliminates duplicated validation and business logic across Rust, TypeScript, mobile, and backend stacks, and how it compares to Protobuf/gRPC, OpenAPI Generator, tRPC, and hand-rolled FFI.
section: Start
order: 2
keywords:
  - why pactum
  - share business logic across platforms rust
  - share validation rules between backend and frontend
  - protobuf grpc alternative json messagepack
  - openapi generator alternative shared logic
  - trpc alternative polyglot rust python go c#
  - zod for rust
  - boltffi unified browser nodejs wasm
---

Modern multi-platform products end up rewriting the same domain rules in three to five languages: TypeScript for the browser, Swift for iOS, Kotlin for Android, and Python, Go, C#, Node.js, or Rust on the server. Types alone do not stop behavior from drifting.

## The Five Problems `pactum` Fixes

1. **Validation & normalization drift:** Trimming emails, enforcing slug charsets, checking `endAtMs > startAtMs`, and returning consistent camelCase `FieldIssue` errors gets re-implemented inconsistently on every client and backend.
2. **Duplicated pure business logic:** Pricing calculations, quota limits (`wip_remaining`), workflow state machines (`allowed_next_columns`), eligibility checks, and URL/text parsers diverge whenever one platform updates first.
3. **Hardcoded route strings & broken paths:** Hand-copying `/api/users/{id}/todos` across Axum, FastAPI, Go `net/http`, ASP.NET Core, Swift, Kotlin, and `fetch` leads to silent 404s and path-traversal bugs.
4. **Parallel FFI & mirror boilerplate:** Maintaining separate browser WASM glue and native Node.js addon mirror structs adds double maintenance. BoltFFI unifies Browser and Node.js on one WASM/TypeScript surface while compiling native Swift, Kotlin, Java, C#, and Python bindings from the same crate.
5. **Accidental IO leakage in shared cores:** Without automated guardrails, shared crates slowly pull in `tokio`, HTTP clients, or database drivers, breaking WebAssembly, iOS, Android, and fast offline tests (see [Testing in Rust](/docs/testing)).

## How `pactum` Compares

> **Legend:** ✅ Built-in / full support · ⚠️ Partial, manual, or single-stack · ❌ Not supported / N/A

| Capability | **pactum** | Protobuf / gRPC | OpenAPI Generator | tRPC | Zod / JSON Schema | Hand-rolled FFI |
|---|---|---|---|---|---|---|
| **Shared executable business logic** (`#[export] fn`) | ✅ Yes (8 targets) | ❌ No | ❌ No | ⚠️ TS only | ❌ No | ⚠️ Manual mirrors |
| **Zod-style normalization & cross-field constraints** | ✅ Built-in (`#[norm]`, `#[check]`, `#[constraint]`) | ⚠️ Plugin (`protovalidate`), no norm | ⚠️ Static schema only | ⚠️ TS only | ⚠️ Validation only | ⚠️ Manual code |
| **JSON + MessagePack dual wire codecs** | ✅ Built-in (`Format::Json` & `Format::Binary`) | ⚠️ Protobuf binary | ⚠️ JSON only | ⚠️ JSON / SuperJSON | ⚠️ JSON only | ⚠️ Manual serde |
| **Typed multi-framework route descriptors** | ✅ Built-in (`Endpoint`, 7 `PathStyle`s) | ✅ gRPC services | ✅ Generated stubs | ⚠️ TS procedures | ❌ No | ⚠️ Manual |
| **Polyglot backend hosts** (Rust, Python, Java, C#, Node) | ✅ All 5 + native clients | ✅ Yes | ✅ Yes | ⚠️ Node/TS only | ⚠️ JS/TS only | ⚠️ High boilerplate |
| **Zero-WASM TypeScript HTTP + WS client** | ✅ Built-in (`pactum-client`) | ⚠️ Separate gRPC-Web | ⚠️ REST only | ✅ Yes | ⚠️ Manual fetch | ❌ No |
| **CI breaking-change diff (`--against main`)** | ✅ Built-in (`cargo pactum diff`) | ✅ `buf breaking` | ⚠️ External tools | ⚠️ Compile-time (monorepo) | ⚠️ External | ❌ No |
| **Zero-IO purity enforcement** | ✅ Built-in (`cargo pactum check`) | ❌ N/A | ❌ N/A | ❌ N/A | ❌ N/A | ⚠️ Manual `cargo tree` |
| **LLM Agent Tool JSON + Agent Skill** | ✅ Built-in (`contract_agent_tools_json`) | ❌ No | ⚠️ Manual conversion | ⚠️ Manual | ⚠️ Partial | ❌ No |

## When Not to Use `pactum`

Choose the right tool for your architecture:

- **Single-language TypeScript monorepo with no mobile/polyglot consumers:** If your entire stack is Next.js + Node.js and you never need Swift, Kotlin, Python, Go, C#, or Rust, **tRPC** or **Zod** alone avoids introducing Rust to your build pipeline.
- **High-throughput internal binary RPC streaming requiring Protobuf wire format:** If your infrastructure already standardizes on HTTP/2 gRPC streaming and `.proto` descriptors across microservices, stay on **Protobuf / gRPC**.
- **Static public REST API with zero shared client logic:** If you only need a hand-written OpenAPI YAML document and have no Rust backend or shared validation/domain rules, plain OpenAPI tooling is simpler.

## Technical FAQ

### Is `pactum` a Zod alternative for Rust?
Yes. For wire models and shared rules, `define_rule!`, `#[norm(...)]`, `#[check(...)]`, and `#[constraint(...)]` provide composable Zod-style normalization and validation pipelines that also export JSON Schema Draft 2020-12, OpenAPI 3.1, TypeScript `.d.ts`, and identical runtime validation across 8 executable targets.

### Do browser frontends have to ship WebAssembly?
No. You choose per client: use **BoltFFI WASM** when you want shared Rust business logic and offline draft validation in the browser, or use **`cargo pactum ts --client` + `pactum-client`** (or `/openapi.json`) for a zero-WASM, zero-dependency TypeScript HTTP and WebSocket client.

### How does `pactum` handle database uniqueness or async policy checks without Tokio in the contract?
Declare a host-resolved trait with `#[export] pub trait UserStore` and attach `resolve(server::email_available)` under `scope(server, resolver = UserStore, feature = "server")`. The contract crate stays 100% IO-free and Tokio-free; FastAPI (`asyncio`), Axum (`tokio`), Node.js (`Promise`), Swift (`async/await`), and Kotlin (`suspend`) supply the concrete async resolver at runtime.

### Can coding agents work in a `pactum` repository safely?
Yes. Install the canonical skill via `npx skills add kevinrodriguez-io/pactum` (or offline `cargo pactum skill`) and enforce the zero-IO boundary automatically with `cargo pactum check` and `cargo pactum diff --against main`.
