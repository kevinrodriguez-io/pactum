//! Catalog discovery, encode/decode, and host-loop shape.

use couple_chat::{
    contract_catalog, couple_command_catalog, decode_couple_command, decode_emoji_ack,
    encode_couple_command, encode_emoji_ack, CoupleCommand, EmojiAck,
};
use wire::{render_idl_json, render_typescript, peek_string_field, WireFormat};

const LIMIT: usize = 512_000;

#[test]
fn catalog_lists_commands_replies_and_invariants() {
    let catalog = couple_command_catalog();
    assert_eq!(catalog.len(), 2);

    let emoji = catalog.iter().find(|c| c.name == "sendSomeEmoji").unwrap();
    assert_eq!(emoji.reply, "EmojiAck");
    assert!(emoji
        .invariants
        .iter()
        .any(|i| i.field.as_deref() == Some("emoji") && i.kind == "string"));

    let typing = catalog.iter().find(|c| c.name == "setTyping").unwrap();
    assert_eq!(typing.reply, "OkView");
}

#[test]
fn decode_rejects_invariant_break() {
    let body = br#"{"command":"sendSomeEmoji","emoji":"","clientId":"c1"}"#;
    let err = decode_couple_command(body, WireFormat::Json).unwrap_err();
    assert_eq!(err.code(), "STRING_TOO_SHORT");
    assert!(err.violations().iter().any(|v| v.field == "emoji"));
}

#[test]
fn json_and_msgpack_round_trip() {
    let command = CoupleCommand::SendSomeEmoji {
        emoji: "  👋  ".into(),
        client_id: "client-1".into(),
    };

    let json = encode_couple_command(command.clone(), WireFormat::Json).unwrap();
    let msgpack = encode_couple_command(command, WireFormat::Binary).unwrap();

    let from_json = decode_couple_command(&json, WireFormat::Json).unwrap();
    let from_msg = decode_couple_command(&msgpack, WireFormat::Binary).unwrap();

    match (from_json, from_msg) {
        (
            CoupleCommand::SendSomeEmoji {
                emoji: a,
                client_id: _,
            },
            CoupleCommand::SendSomeEmoji {
                emoji: b,
                client_id: _,
            },
        ) => {
            assert_eq!(a, "👋");
            assert_eq!(b, "👋");
        }
        _ => panic!("unexpected variant"),
    }
}

#[test]
fn older_payload_missing_optional_field_decodes() {
    #[derive(Debug, Clone, serde::Serialize, serde::Deserialize, wire::WireModel)]
    struct Newer {
        #[norm(trim)]
        #[check(string(min = 1, max = 32))]
        name: String,
        #[serde(default)]
        nickname: Option<String>,
    }

    let older = br#"{"name":"Ada"}"#;
    let value: Newer = wire::decode(older, WireFormat::Json, LIMIT).unwrap();
    assert_eq!(value.name, "Ada");
    assert_eq!(value.nickname, None);

    let named = rmp_serde::to_vec_named(&serde_json::json!({ "name": "Ada" })).unwrap();
    let value: Newer = wire::decode(&named, WireFormat::Binary, LIMIT).unwrap();
    assert_eq!(value.name, "Ada");
    assert_eq!(value.nickname, None);
}

#[test]
fn host_loop_decode_process_encode_client_decode() {
    // Host discovers commands.
    for spec in couple_command_catalog() {
        assert!(!spec.name.is_empty());
        assert!(!spec.reply.is_empty());
    }

    let body = encode_couple_command(
        CoupleCommand::SendSomeEmoji {
            emoji: "❤️".into(),
            client_id: "c1".into(),
        },
        WireFormat::Json,
    )
    .unwrap();

    // Host validates through Rust.
    let command = decode_couple_command(&body, WireFormat::Json).unwrap();

    // Host processes with its own tools, then builds the declared reply.
    let reply = match command {
        CoupleCommand::SendSomeEmoji { emoji, client_id } => {
            assert_eq!(emoji, "❤️");
            assert_eq!(client_id, "c1");
            EmojiAck { ok: true }
        }
        CoupleCommand::SetTyping { .. } => panic!("unexpected"),
    };

    let bytes = encode_emoji_ack(reply, WireFormat::Json).unwrap();

    // Client decodes the same response type.
    let ack = decode_emoji_ack(&bytes, WireFormat::Json).unwrap();
    assert!(ack.ok);
}

#[test]
fn peek_id_without_full_validation() {
    let body = br#"{"id":"req-9","command":"sendSomeEmoji","emoji":"","clientId":"c"}"#;
    let id = peek_string_field(body, WireFormat::Json, "id").unwrap();
    assert_eq!(id.as_deref(), Some("req-9"));
}

#[test]
fn idl_and_typescript_match_catalog() {
    let catalog = contract_catalog();
    let idl = render_idl_json(&catalog).unwrap();
    assert!(idl.contains("sendSomeEmoji"));
    assert!(idl.contains("EmojiAck"));

    let dts = render_typescript(&catalog);
    assert!(dts.contains("sendSomeEmoji"));
    assert!(dts.contains("CommandSpec"));
}

#[test]
fn public_api_has_no_controller_or_dispatch() {
    let src = include_str!("../src/lib.rs");
    assert!(!src.contains("Controller"));
    assert!(!src.contains("dispatch"));
    assert!(!src.contains("ws_channel"));
}
