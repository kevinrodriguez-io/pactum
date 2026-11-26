//! Peer chat contract. No sockets, no database.

use serde::{Deserialize, Serialize};
use wire::{export, wire_rule, WireModel};

#[cfg(feature = "uniffi")]
wire::setup_uniffi!();

/// Lowercase handle: 2..=24 chars of `a-z`, `0-9`, `_`, `-`.
#[wire_rule(code = "INVALID_HANDLE")]
pub fn peer_handle(val: &mut String) -> Result<(), &'static str> {
    let cleaned: String = val.chars().filter(|ch| !ch.is_whitespace()).collect();
    let lower = cleaned.to_lowercase();
    let ok = (2..=24).contains(&lower.len())
        && lower
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-');
    if ok {
        *val = lower;
        Ok(())
    } else {
        Err("handle must be 2..=24 chars of a-z, 0-9, _ or -")
    }
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(tag = "command", rename_all = "camelCase")]
pub enum PeerCommand {
    #[reply(SessionReady)]
    Identify {
        #[check(rule = peer_handle)]
        handle: String,
    },
    #[reply(MessageAck)]
    #[serde(rename_all = "camelCase")]
    SendMessage {
        #[check(rule = peer_handle)]
        to_peer: String,
        #[norm(trim)]
        #[check(string(min = 1, max = 2000))]
        body: String,
        #[check(string(min = 1, max = 64))]
        client_id: String,
    },
    #[reply(OkView)]
    #[serde(rename_all = "camelCase")]
    ReactMessage {
        #[check(number(min = 1))]
        message_id: i64,
        #[norm(trim)]
        #[check(string(min = 1, max = 32))]
        emoji: String,
    },
    #[reply(OkView)]
    #[serde(rename_all = "camelCase")]
    SetTyping {
        #[check(rule = peer_handle)]
        to_peer: String,
        typing: bool,
    },
    #[reply(HistoryView)]
    #[serde(rename_all = "camelCase")]
    LoadHistory {
        #[check(rule = peer_handle)]
        with_peer: String,
        #[check(number(min = 1, max = 100))]
        limit: u32,
    },
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct SessionReady {
    pub handle: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct MessageAck {
    pub message_id: i64,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct OkView {
    pub ok: bool,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct ChatMessage {
    pub id: i64,
    pub from_peer: String,
    pub body: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct HistoryView {
    #[check(nested)]
    pub messages: Vec<ChatMessage>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, WireModel)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PeerEvent {
    #[serde(rename_all = "camelCase")]
    MessageReceived {
        id: i64,
        from_peer: String,
        body: String,
    },
    #[serde(rename_all = "camelCase")]
    ReactionUpdated { message_id: i64, emoji: String },
    #[serde(rename_all = "camelCase")]
    PeerTyping { from_peer: String, typing: bool },
}

#[export]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, WireModel)]
#[serde(tag = "frame", rename_all = "camelCase")]
pub enum PeerServerFrame {
    MessageAck { id: String, message_id: i64 },
    Ok { id: String },
    Session { id: String, handle: String },
    History { id: String, messages: Vec<ChatMessage> },
    Event { event: PeerEvent },
    Error { id: String, reason: String },
}

pub fn contract_catalog() -> wire::ContractCatalog {
    use wire::DescribeModel;
    wire::ContractCatalog::new("peer-chat", env!("CARGO_PKG_VERSION"))
        .with_commands(peer_command_catalog())
        .with_events(vec![
            "messageReceived".into(),
            "reactionUpdated".into(),
            "peerTyping".into(),
        ])
        .with_models(vec![
            PeerCommand::model_schema(),
            SessionReady::model_schema(),
            MessageAck::model_schema(),
            OkView::model_schema(),
            ChatMessage::model_schema(),
            HistoryView::model_schema(),
            PeerEvent::model_schema(),
            PeerServerFrame::model_schema(),
        ])
}
