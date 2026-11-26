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
pub enum PeerCommand {
    #[reply(MessageAck)]
    SendMessage {
        #[norm(trim)]
        #[check(string(min = 1, max = 2000))]
        body: String,
        #[check(string(min = 1, max = 64))]
        client_id: String,
    },
    #[reply(OkView)]
    SetTyping { typing: bool },
}

#[derive(Debug, Clone, WireModel, Serialize, Deserialize)]
#[export]
pub struct MessageAck { pub ok: bool }

#[derive(Debug, Clone, WireModel, Serialize, Deserialize)]
#[export]
pub struct OkView { pub ok: bool }
```

Host loop:

```text
for spec in peer_command_catalog():
    register(spec.name, spec.reply)

command = decode_peer_command(body, WireFormat::Json)
reply   = host_process(command)
bytes   = encode_message_ack(reply, WireFormat::Json)
```

## Examples

| Example | Transport | Backend | Clients |
|---|---|---|---|
| `examples/peer-chat` | WebSocket | Node.js + SQLite | Android Compose, iOS SwiftUI |
| `examples/todos` | HTTP | Python FastAPI + SQLite | React |
| `examples/group-chat` | HTTP + WebSocket | Rust Axum + SQLite | React, Kotlin, SwiftUI |
| `examples/bookmarks` | HTTP | Go + SQLite | React |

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
