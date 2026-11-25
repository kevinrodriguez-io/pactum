# wire

Transport-free Rust contract primitives for AI agents and multi-language hosts.

Rust owns annotated models, command invariants, and encode/decode. A host framework discovers each command and its response type, validates the body through Rust, runs its own logic, and encodes a Rust response that the client decodes.

## Boundary

- **Model:** `#[norm]`, `#[check]`, `#[constraint]`, `#[wire_rule]`
- **Controller:** the host (Node, Python, Kotlin, Swift, Rust, …)
- **View:** a response type the host builds; Rust only encodes it

No HTTP router, no WebSocket server, no database, no controller trait, no dispatch.

## Quick shape

```rust
use serde::{Deserialize, Serialize};
use wire::{export, WireModel, WireFormat, encode, decode};

#[derive(Debug, Clone, WireModel, Serialize, Deserialize)]
#[export]
#[serde(tag = "command", rename_all = "camelCase")]
pub enum CoupleCommand {
    #[reply(EmojiAck)]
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

#[derive(Debug, Clone, WireModel, Serialize, Deserialize)]
#[export]
pub struct EmojiAck { pub ok: bool }

#[derive(Debug, Clone, WireModel, Serialize, Deserialize)]
#[export]
pub struct OkView { pub ok: bool }
```

Host loop:

```text
for spec in couple_command_catalog():
    register(spec.name, spec.reply)

command = decode_couple_command(body, WireFormat::Json)
reply   = host_process(command)
bytes   = encode_emoji_ack(reply, WireFormat::Json)
```

## Crates

| Crate | Role |
|---|---|
| `wire-annotations` | Normalization and validation runtime |
| `wire-annotations-macros` | `WireModel`, `wire_rule` |
| `wire-core` | MessagePack/JSON codec, catalog, IDL |
| `wire-macros` | `#[export]`, `#[describe]` |
| `wire` | Facade |

## License

Apache-2.0
