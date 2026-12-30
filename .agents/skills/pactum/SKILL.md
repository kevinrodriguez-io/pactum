---
name: pactum
description: Author transport-free Rust contracts and shared pure business logic with pactum (annotated models, composable Zod-style rules, command invariants, #[export] domain functions, MessagePack/JSON codecs, typed Endpoint routes, OpenAPI 3.1/JSON Schema, and polyglot BoltFFI bindings). Use when setting up a contract crate in new or existing projects, standardizing or migrating existing shared Rust cores (rust-domain, hand-rolled FFI, wasm-bindgen, or serde DTO crates), adding models/commands/operations/rules, or sharing any pure business logic (calculations, state machines, permissions, derived state, parsers, and validation) across client and server surfaces.
license: Apache-2.0
compatibility: Requires Rust 1.90+, cargo, and cargo-pactum (or pactum = "0.8"). Optional polyglot bindings use BoltFFI 0.33.2 (`boltffi_cli`) for Swift, Kotlin, Java, C#, Python, and Browser/Node.js WASM.
metadata:
  version: "0.8.0"
  verified-on: "2026-12-29"
---

# Pactum contracts & shared business logic

Rust owns the values that cross the wire, the invariants on those values, and **any deterministic pure business logic** shared across surfaces (web, iOS, Android, desktop, CLI, and server hosts) so behavior never drifts. The host owns routing, controllers, auth, and databases.

## Non-negotiable rules

1. **Contract and logic crates stay free of IO.** No HTTP, WebSocket, database, or async-runtime crates in `*-contract` (`contract`) or `*-logic` (`logic`) crates. Lint with `cargo pactum check`. (Host-resolved async traits and `async fn` are allowed because the host runtime drives them.)
2. **Do not generate handlers.** Author types, `#[norm]` / `#[check]` / `#[constraint]`, `define_rule!`, `#[pactum_rule]`, `#[reply(Type)]`, `pactum::contract!`, `#[pactum::export] pub trait`, and `#[pactum::export] pub [async] fn` (or `#[boltffi::export]`). Never add `Controller`, `dispatch`, routers, or `ws_channel`.
3. **Share business logic in Rust instead of duplicating it.** Put pricing/fee/quota calculations, state machines & allowed-action queries, permission/eligibility checks, derived view/UI state, text/URL parsers, live draft validators (`pactum::validate_model`), and host-resolved async logic (`#[export] trait` + `#[export] async fn`) outside `pactum::contract!` so every surface produces identical results.
4. **Scope server-only / client-only checks cleanly.** Use `#[check(server(...))]` / `#[check(client(...))]` and `#[export(scope(server, resolver = ServerDb, feature = "server"))]` so clients validate shared rules without stubbing server checks, and use `cargo pactum bindgen --features <csv>` for split isomorphic builds.
5. **Pin FFI crates exactly** when bindings are in scope: `boltffi = "=0.33.2"`, matching `boltffi` CLI `0.33.2` and `@boltffi/runtime@0.33.2`. Pure-Rust deps use SemVer ranges locked by `Cargo.lock`. See [references/versions.md](references/versions.md).
6. **One reply type per command.** `#[reply(EmojiAck)]` is verified at compile time. Use `#[export(reply_enum = PeerReply)]` for a generated reply union, or a single response enum.
7. **Single `pactum` dependency in contracts & logic crates.** Re-exports `Model`, `define_rule`, `pactum_rule`, `export`, `async_trait`, `describe`, `contract`, `Error`, `Format`, `validate_model`, `validate_model_scoped`, and `validate_model_async`.
8. **Export typed `Endpoint` metadata, never router glue.** Annotate HTTP operations in `pactum::contract!` with `@ METHOD "/path/{id}" = status` (trailing wildcards `{*rest}`; `:id` / `*rest` inputs also normalize). `contract!` emits `Endpoint`, `route_of`, `route_with`, traversal-safe `format_path`, and OpenAPI 3.1 (`{*rest}` -> `{rest}` with `"x-pactum-wildcard": true`).
9. **Add `Copy` to primitive-only `#[export]` structs.** BoltFFI promotes structs containing only primitive fields (e.g. `OkView { ok: bool }`, `MessageAck { message_id: i64 }`) to zero-copy direct structs, which requires `#[derive(Copy)]`.
10. **Reserve JSON/MessagePack for IO edges; keep in-memory FFI direct.** Use generated `validate_<model>_host(value)` and `#[pactum::export] pub fn` (with borrowed `&str` and primitive `&[T]`) for in-memory checks and logic, avoid redundant JS/Node buffer copies (`.slice()`, `Buffer.from(bytes)`), reuse `TextEncoder`/`TextDecoder`, and memoize or batch UI loops. See [references/client-boltffi.md](references/client-boltffi.md) and [references/business-logic.md](references/business-logic.md).

## Quick setup (new or existing projects)

Install the CLIs once: `cargo install cargo-pactum` and `cargo install boltffi_cli --version 0.33.2` (or download the prebuilt `boltffi` 0.33.2 binary).

- **Greenfield or existing non-Rust repo (Python, Node, .NET, Java, React, mobile):**
  `cargo pactum init my-app [--with-logic] [--targets wasm,python]` creates a workspace `Cargo.toml`, `contract/` (`cdylib`/`staticlib`/`rlib` + feature-gated `boltffi`), starter `src/logic.rs`, round-trip test, a `pactum.toml` with one `[[target]]` per requested target (when `--targets` is set), and installs this skill. One BoltFFI WASM package covers both browser frontends and Node.js servers.
- **Existing Rust workspace or single crate:**
  `cargo pactum init my-app` inside the repo root creates `crates/my-app-contract` (plus `*-logic` with `--with-logic`) and wires it into `[workspace].members` without clobbering existing crates.
- **Existing shared Rust core (`rust-domain`, hand-rolled FFI, `wasm-bindgen`):**
  Either wrap `core/` alongside a new `*-contract` crate or adopt `pactum` in-place while preserving existing IDE project boundaries and host IO pipelines. See [references/existing-rust-cores.md](references/existing-rust-cores.md).

See [references/setup-and-adoption.md](references/setup-and-adoption.md) for manual `Cargo.toml` anatomy, incremental adoption, and target wiring.

## Adding a new item to a contract

Use `cargo pactum add` or edit `src/lib.rs` / `src/logic.rs` directly:

- **HTTP operation:** `cargo pactum add operation create_item --method POST --path "/api/items" --body CreateItemBody --response ItemView --status 201 [--params <T>] [--query <T>] [--headers <T>] [--errors 404,409]` -> bind host route from `Endpoint::CreateItem` / `route_of(Endpoint.CREATE_ITEM)`. Document operations with leading `///` comments (and `#[deprecated]` / `#[pactum(deprecated)]`) inside `contract! { operations: [...] }`.
- **WebSocket command:** `cargo pactum add command SendPing --reply PongView` -> add `#[serde(rename_all = "camelCase")]` on struct variants so field wire keys match schemas.
- **Model / field:** `cargo pactum add model ItemView --fields "id:String,title:String"` -> for non-breaking evolution on existing payloads, add `Option<T>` with `#[serde(default)]`.
- **Rule or pure logic:** `cargo pactum add rule slug_label` / `cargo pactum add logic quote_total` / `cargo pactum add logic validate_draft`.

Then verify and regenerate bindings: `cargo test --workspace && cargo pactum check && cargo pactum bindgen --lang <target>`. See [references/adding-items.md](references/adding-items.md).

## Minimum shape (Contract + Shared Logic)

```rust
use serde::{Deserialize, Serialize};
use pactum::{contract, define_rule, export, validate_model, Error, Model};

#[cfg(feature = "boltffi")]
pactum::setup_boltffi!();

define_rule! {
    pub rule emoji_text: String => [
        norm(trim),
        check(string(min = 1, max = 32)),
    ];
}

#[export(reply_enum = PeerReply)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Model)]
#[serde(tag = "command", rename_all = "camelCase")]
pub enum PeerCommand {
    #[reply(EmojiAck)]
    #[serde(rename_all = "camelCase")]
    SendEmoji {
        #[check(rule = emoji_text)]
        emoji: String,
        #[check(string(min = 1, max = 64))]
        client_id: String,
    },
    #[reply(OkView)]
    SetTyping { typing: bool },
}

#[export]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Model)]
pub struct EmojiAck { pub ok: bool }

#[export]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Model)]
pub struct OkView { pub ok: bool }

// Pure business logic outside `contract!`, shared across Rust, Browser & Node WASM, Swift, Kotlin, Java, Python, C#.
#[export]
pub fn can_send_emoji(from_id: &str, to_id: &str, emoji: &str) -> bool {
    !from_id.trim().is_empty() && from_id.trim() != to_id.trim() && !emoji.trim().is_empty()
}

#[export]
pub fn validate_emoji_draft(emoji: &str, client_id: &str) -> Result<PeerCommand, Error> {
    validate_model(PeerCommand::SendEmoji {
        emoji: emoji.to_string(),
        client_id: client_id.to_string(),
    })
}

contract! {
    name: "peer-chat",
    commands: [PeerCommand],
    operations: [
        health() -> OkView @ GET "/health" = 200,
    ],
    models: [EmojiAck, OkView, PeerReply],
}
```

## Target Compatibility Matrix

> ✅ Supported · ⚠️ Server-side only · ❌ Not executable (static spec outlier)

| Target | Codecs (`JSON` &amp; `MsgPack`) | Typed Routes | `#[norm]` &amp; `#[constraint]` | `#[pactum::export]` *(sync + async)* | Direct `#[boltffi::export]` |
|---|---|---|---|---|---|
| **Rust** (`rlib`) | ✅ Both | ✅ `Endpoint` | ✅ Auto | ✅ Native | ✅ Native |
| **Browser (`BoltFFI WASM`)** | ✅ Both | ✅ `routeOf` | ✅ Auto | ✅ `Promise` (`bundler`/`web`) | ✅ Native |
| **Node.js (`BoltFFI WASM`)** | ✅ Both | ✅ `routeOf` | ✅ Auto | ✅ `Promise` (`node.js`) | ✅ Native |
| **Swift (`iOS / macOS`)** | ✅ Both | ✅ `routeOf` | ✅ Auto | ✅ `async throws` | ✅ Native |
| **Kotlin (`Android / JVM`)** | ✅ Both | ✅ `routeOf` | ✅ Auto | ✅ `suspend fun` (direct JNI) | ✅ Native |
| **Java (`JVM`)** | ✅ Both | ✅ `routeOf` | ✅ Auto | ✅ `CompletableFuture` | ✅ Native |
| **Python (`CPython C-ext`)** | ✅ Both | ✅ `route_of` | ✅ Auto | ✅ `asyncio` (sync callbacks) | ✅ Native |
| **C# (`.NET`)** | ✅ Both | ✅ `RouteOf` | ✅ Auto | ✅ `Task<T>` | ✅ Native |
| **OpenAPI 3.1** *(outlier)* | ⚠️ JSON only | ✅ `paths` | ⚠️ Server-side (`422`) | ❌ Not executable | ❌ Not executable |

## Reference map

| File | Use when |
|---|---|
| [references/setup-and-adoption.md](references/setup-and-adoption.md) | Greenfield setup, existing Rust/polyglot repos, `Cargo.toml` & BoltFFI target config |
| [references/migrating-to-boltffi.md](references/migrating-to-boltffi.md) | Upgrading existing `pactum` repos from UniFFI / NAPI-RS / `ubrn` / Go to BoltFFI `0.33.2` (full skill: `pactum-migrate-boltffi`) |
| [references/existing-rust-cores.md](references/existing-rust-cores.md) | Standardizing existing shared Rust cores (including `rust-domain`, custom FFI, `wasm-bindgen`, `serde` DTO crates) |
| [references/adding-items.md](references/adding-items.md) | Step-by-step recipes for operations, commands, events, fields, rules & logic |
| [references/versions.md](references/versions.md) | Pinning BoltFFI vs pure-Rust crates |
| [references/annotations-model.md](references/annotations-model.md) | `define_rule!`, `#[pactum_rule]`, `#[norm]`, `#[check]`, `each`/`any`/`not`, `with`, `#[constraint]` |
| [references/business-logic.md](references/business-logic.md) | Exporting pure `#[export] pub fn` logic, `*-logic` crates: calculations, state machines, permissions, derived state, parsers & validation |
| [references/types-and-codec.md](references/types-and-codec.md) | Commands, `reply_enum`, `ServerEnvelope`, `contract!`, JSON Schema & OpenAPI 3.1 |
| [references/hosts.md](references/hosts.md) | Typed `Endpoint` & `route_of`, Rust/Node/Python/C#/Java hosts, OpenAPI consumers |
| [references/client-boltffi.md](references/client-boltffi.md) | Swift/Kotlin/Java/Browser & Node WASM `Endpoint`, encode -> send -> decode, client logic, `PactumBindError` |

## Fast sanity checks

- `cargo pactum check` discovers globbed workspace crates (honoring `exclude` and optional `pactum.toml` `[check]` overrides), checks default + optional feature dependency trees for banned IO/DB/runtime crates, and AST-checks `.rs` sources (banning `std::{fs,net,process,env}`, `std::os::*` IO handles, `include*!` file embeds, `trait Controller`, `fn dispatch`, `fn/mod ws_channel` while ignoring `#[cfg(test)]`, comments, strings, and unrelated domain names).
- `cargo pactum doctor [--json]` diagnoses Rust MSRV, `pactum.toml` health, `Cargo.lock` `boltffi` version alignment, `boltffi` CLI version, and required target toolchains (`wasm32-unknown-unknown`, `wasm-opt`, `@boltffi/runtime`, Node).
- `cargo pactum dev [--artifacts-only] [--once]` watches contract/logic crates and incrementally re-runs `check`, `[[artifact]]` schema/client outputs, and `[[target]]` bindgens.
- Every `#[serde(rename_all = "camelCase")]` field reports wire keys (`clientId`) in `FieldIssue.field` and `FieldSchema.name`.
- `cargo pactum idl [-p <crate>]` extracts ContractCatalog IDL JSON directly without a hand-written binary.
- `cargo pactum diff old.idl.json new.idl.json` (or `--against <git-ref>`) catches breaking contract changes in CI.
- `cargo pactum typescript [<idl.json> | -p <crate>] --out contract.generated.d.ts` (or `--client [--types-import ./types] [--runtime-import pactum-client] --out contract.client.ts`, or `contract_typescript()` / `contract_typescript_client()`) emits standalone TypeScript discriminated unions, operation maps, or a thin transport-agnostic typed HTTP/WebSocket client backed by `pactum-client` (`PactumTransport` + `createFetchTransport` / `PactumWsTransport` + `createWebSocketTransport`, `ts` alias supported).
- `cargo pactum bindgen --lang <python|kotlin|swift|java|cs|wasm>` (or `--all` with `pactum.toml`) rebuilds BoltFFI target bindings cleanly.
