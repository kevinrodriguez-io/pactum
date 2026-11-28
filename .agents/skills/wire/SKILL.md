---
name: wire
description: Author transport-free Rust wire contracts and shared pure business logic — annotated models, composable Zod-style rules, command invariants, #[export] domain functions, encode/decode, OpenAPI 3.1/JSON Schema, and a discoverable command catalog. Hosts own routing, controllers, and databases. Use when defining backend-client message contracts, MessagePack/JSON codecs, UniFFI/NAPI types, shared client/server validation, or deterministic business rules.
license: Apache-2.0
compatibility: Requires Rust 1.90+ and cargo. Optional UniFFI bindgen uses the in-workspace uniffi =0.31.2 binaries.
metadata:
  version: "0.3.0"
  verified-on: "2026-11-27"
---

# Wire contracts & shared business logic

Rust owns the values that cross the wire, the invariants on those values, and deterministic pure business rules shared across clients and servers. The host owns routing, processing, the database, and tooling.

A host framework discovers the contract from Rust, then for each message:

1. Look up the command, operation, and response type it emits.
2. Pass the body bytes to Rust. Rust normalizes and checks every invariant.
3. Run shared pure domain rules (`#[export] pub fn`) and process the validated value with the host's own code.
4. Build the declared Rust response and pass it to Rust to encode.
5. Send those bytes. The client decodes them into the same response type (or consumes OpenAPI 3.1 / JSON Schema without WASM).

## Non-negotiable rules

1. **Contract and logic crates stay free of IO.** No HTTP, WebSocket, database, or async-runtime crates in `*-contract` or `*-logic` crates. Lint with `cargo run -p wire-cli -- check`.
2. **Do not generate handlers.** Agents add types, `#[norm]` / `#[check]` / `#[constraint]`, `define_rule!`, `#[reply(Type)]`, `wire::contract!`, and pure `#[wire::export] pub fn` or `#[uniffi::export]` business rules (in `src/logic.rs` or a `*-logic` crate). They do not add `Controller`, `dispatch`, routers, or a channel macro.
3. **Share pure business logic in Rust instead of duplicating it.** Put live form/draft validators (`wire::validate_model`), workflow state transitions, scoring/pricing formulas, and parsers outside `wire::contract!`. Prefer `#[wire::export]` (especially when Node.js NAPI, `WireError` bridging, or optional `uniffi` feature-gating is needed); direct `#[uniffi::export]` also works out of the box alongside `wire::setup_uniffi!()` for UniFFI-only stacks.
4. **Pin FFI crates exactly** when bindings are in scope: `uniffi = "=0.31.2"`, with the in-workspace bindgen. Pure-Rust dependencies use standard SemVer ranges locked by `Cargo.lock`. See [references/versions.md](references/versions.md).
5. **One reply type per command.** `#[reply(EmojiAck)]` is validated at compile time. Use `#[export(reply_enum = PeerReply)]` for a generated reply union, or a single response enum.
6. **Single `wire` dependency in contracts & logic crates.** Re-exports `WireModel`, `wire_rule`, `define_rule`, `export`, `describe`, `contract`, and `validate_model` under `wire`.
7. **Export typed `Endpoint` metadata, never router glue.** Annotate HTTP operations in `wire::contract!` with `@ METHOD "/path/{id}" = status` (trailing wildcards use `{*rest}`; `:id` / `*rest` inputs also normalize cleanly). `contract!` emits `Endpoint`, `route_of` (`path`, `colon_path`, `pattern`, `segments`), `route_with(endpoint, WirePathStyle)`, and traversal-safe `format_path(endpoint, args)`, while OpenAPI 3.1 normalizes `{*rest}` -> `{rest}` (`x-wire-wildcard: true`).

## Minimum shape (Contract + Shared Logic)

```rust
use serde::{Deserialize, Serialize};
use wire::{contract, define_rule, export, validate_model, WireError, WireModel};

define_rule! {
    pub rule emoji_text: String => [
        norm(trim),
        check(string(min = 1, max = 32)),
    ];
}

#[export(reply_enum = PeerReply)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, WireModel)]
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, WireModel)]
pub struct EmojiAck { pub ok: bool }

#[export]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, WireModel)]
pub struct OkView { pub ok: bool }

// Pure business logic outside `contract!` — shared across Rust, WASM2, Swift, Kotlin, Python, Go, C#, Node.
#[export]
pub fn validate_emoji_draft(emoji: &str, client_id: &str) -> Result<PeerCommand, WireError> {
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

Generated surface: `decode_*`, `encode_*`, `decode_*_with`, `encode_*_with`, `*_catalog`, `#[export]` pure logic wrappers (`*_napi` / UniFFI), `PeerReply`, `Endpoint`, `route_of`, `route_with`, `format_path`, `contract_catalog`, `contract_operations`, `contract_idl_json`, `contract_json_schema`, `contract_openapi_json`, `contract_agent_tools_json`, plus `*_host` (UniFFI) / `*_napi` wrappers.

## Target Compatibility Matrix

> ✅ Supported · ⚠️ Partial / manual or server-side only · ❌ Not executable (static spec outlier)

| Target | Codecs (`JSON` &amp; `MsgPack`) | Typed Routes | `#[norm]` &amp; `#[constraint]` | `#[wire::export] fn` *(recommended)* | Direct `#[uniffi::export] fn` |
|---|---|---|---|---|---|
| **Rust** (`rlib`) | ✅ Both | ✅ `Endpoint` | ✅ Auto | ✅ Native | ✅ Native |
| **Browser (`WASM2`)** | ✅ Both | ✅ `routeOf` | ✅ Auto | ✅ UniFFI | ✅ UniFFI |
| **Swift (`iOS / macOS`)** | ✅ Both | ✅ `routeOf` | ✅ Auto | ✅ UniFFI | ✅ UniFFI |
| **Kotlin (`Android / JVM`)** | ✅ Both | ✅ `routeOf` | ✅ Auto | ✅ UniFFI | ✅ UniFFI |
| **Python** | ✅ Both | ✅ `route_of` | ✅ Auto | ✅ UniFFI | ✅ UniFFI |
| **Go** | ✅ Both | ✅ `RouteOf` | ✅ Auto | ✅ UniFFI | ✅ UniFFI |
| **C# (`.NET`)** | ✅ Both | ✅ `RouteOf` | ✅ Auto | ✅ UniFFI | ✅ UniFFI |
| **Node.js (`NAPI-RS`)** | ✅ Both | ✅ `routeOfNapi` | ✅ Auto | ✅ `*_napi` | ⚠️ Manual NAPI wrapper |
| **OpenAPI 3.1** *(outlier)* | ⚠️ JSON only | ✅ `paths` | ⚠️ Server-side (`422`) | ❌ Not executable | ❌ Not executable |

## Reference map

| File | Use when |
|---|---|
| [references/versions.md](references/versions.md) | Pinning FFI vs pure-Rust crates |
| [references/annotations-model.md](references/annotations-model.md) | `define_rule!`, `#[norm]`, `#[check]`, `each`/`any`/`not`, `with = ...`, `#[constraint]` |
| [references/business-logic.md](references/business-logic.md) | Exporting pure `#[export] pub fn` rules, `*-logic` crates, `validate_model`, form validation |
| [references/types-and-codec.md](references/types-and-codec.md) | Commands, `reply_enum`, `ServerEnvelope`, `contract!`, JSON Schema & OpenAPI 3.1 |
| [references/hosts.md](references/hosts.md) | Typed `Endpoint` & `route_of`, Rust/Node/Python/Go hosts, OpenAPI consumers |
| [references/client-uniffi.md](references/client-uniffi.md) | Swift/Kotlin/WASM2 `Endpoint`, encode -> send -> decode, client logic, `WireBindError` |

## Fast sanity checks

- `cargo run -p wire-cli -- check` verifies every `*-contract` and `*-logic` crate has zero IO/DB/runtime crates, zero `Controller`/`dispatch`/`ws_channel` hits, and a valid `SKILL.md`.
- Every `#[serde(rename_all = "camelCase")]` field reports wire keys (`clientId`) in `FieldIssue.field` and `FieldSchema.name`.
- HTTP hosts and UniFFI/WASM2 clients pull paths/methods from `Endpoint` / `route_of(Endpoint.*)` rather than duplicating route strings (and zero-WASM clients consume `contract_openapi_json()` / `cargo wire openapi`).
- `cargo run -p wire-cli -- diff old.idl.json new.idl.json` catches breaking contract changes in CI.
- Round-trip tests cover `WireFormat::Binary` (MessagePack named maps) and `WireFormat::Json`, plus any exported `logic` functions.
