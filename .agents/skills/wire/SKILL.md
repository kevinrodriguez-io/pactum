---
name: wire
description: Author transport-free Rust wire contracts — annotated models, command invariants, encode/decode, and a discoverable command catalog. Hosts own routing, controllers, and databases. Use when defining backend-client message contracts, MessagePack/JSON codecs, UniFFI-facing types, or validation shared by clients and servers.
license: Apache-2.0
compatibility: Requires Rust 1.90+ and cargo. Optional UniFFI bindgen uses the in-workspace uniffi =0.32.1 binaries.
metadata:
  version: "0.1.0"
  verified-on: "2026-11-25"
---

# Wire contracts

Rust owns the values that cross the wire and the invariants on those values. The host owns routing, processing, the database, and tooling.

A host framework discovers the contract from Rust, then for each message:

1. Look up the command and the response type it emits.
2. Pass the body bytes to Rust. Rust normalizes and checks every invariant.
3. Process the validated value with the host's own code.
4. Build the declared Rust response and pass it to Rust to encode.
5. Send those bytes. The client decodes them into the same response type and acts on it.

## Non-negotiable rules

1. **Contract crates stay free of IO.** No HTTP, WebSocket, database, or async-runtime crates in a contract crate. Lint with `cargo tree`.
2. **Do not generate handlers.** Agents add types, `#[norm]` / `#[check]` / `#[constraint]`, and `#[reply(Type)]`. They do not add `Controller`, `dispatch`, routers, or a channel macro.
3. **Pin UniFFI exactly** when bindings are in scope: `uniffi = "=0.32.1"`, with the in-workspace bindgen. See [references/versions.md](references/versions.md).
4. **One reply type per command.** `#[reply(EmojiAck)]` is catalog data. A command with multiple success shapes uses a single response enum as that reply.
5. **`WireModel` expands to `::wire_annotations::` paths.** Depend on both `wire` and `wire-annotations` in contract crates.

## Minimum shape

```rust
use serde::{Deserialize, Serialize};
use wire::{export, WireModel};

#[export]
#[derive(Debug, Clone, Serialize, Deserialize, WireModel)]
#[serde(tag = "command", rename_all = "camelCase")]
pub enum CoupleCommand {
    #[reply(EmojiAck)]
    #[serde(rename_all = "camelCase")]
    SendSomeEmoji {
        #[norm(trim)]
        #[check(string(min = 1, max = 32))]
        emoji: String,
        #[check(string(min = 1, max = 64))]
        client_id: String,
    },
    #[reply(OkView)]
    SetTyping { typing: bool },
}

#[export]
#[derive(Debug, Clone, Serialize, Deserialize, WireModel)]
pub struct EmojiAck { pub ok: bool }

#[export]
#[derive(Debug, Clone, Serialize, Deserialize, WireModel)]
pub struct OkView { pub ok: bool }
```

Generated surface: `decode_couple_command`, `encode_couple_command`, `couple_command_catalog`, plus the same pair for each exported type. No dispatch.

## Reference map

| File | Use when |
|---|---|
| [references/versions.md](references/versions.md) | Pinning crates and toolchains |
| [references/annotations-model.md](references/annotations-model.md) | `#[norm]`, `#[check]`, `#[constraint]`, `#[wire_rule]` |
| [references/types-and-codec.md](references/types-and-codec.md) | Commands, replies, events, encode/decode, serde tags |
| [references/hosts.md](references/hosts.md) | Host loop after decode |
| [references/client-uniffi.md](references/client-uniffi.md) | Swift/Kotlin encode → send → decode |

## Fast sanity checks

- `cargo tree` on the contract crate shows no HTTP, WebSocket, database, or tokio.
- Grep the contract crate for `Controller`, `dispatch`, and `ws_channel` — expect zero hits.
- `couple_command_catalog()` (or the crate's catalog) lists every command, each invariant, and the reply type.
- A body that breaks an invariant fails in `decode` with that invariant's code.
- Round-trip tests cover `WireFormat::Binary` (MessagePack named maps) and `WireFormat::Json`.
