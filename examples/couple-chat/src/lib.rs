//! Couple-chat contract: commands, replies, and events. No handlers.

use serde::{Deserialize, Serialize};
use wire::{export, WireModel};

#[cfg(feature = "uniffi")]
uniffi::setup_scaffolding!();

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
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
    #[serde(rename_all = "camelCase")]
    SetTyping { typing: bool },
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct EmojiAck {
    pub ok: bool,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct OkView {
    pub ok: bool,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum CoupleEvent {
    #[serde(rename_all = "camelCase")]
    PartnerTyping { typing: bool },
    #[serde(rename_all = "camelCase")]
    EmojiReceived { emoji: String, from: String },
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct CreateNoteBody {
    #[norm(trim)]
    #[check(string(min = 1, max = 2000))]
    pub body: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct NoteView {
    pub note_id: String,
}

/// Full catalog a host framework discovers at startup.
pub fn contract_catalog() -> wire::ContractCatalog {
    use wire::DescribeModel;
    wire::ContractCatalog::new("couple-chat", env!("CARGO_PKG_VERSION"))
        .with_commands(couple_command_catalog())
        .with_operations(vec![wire::OperationSpec {
            name: "create_note".into(),
            body: "CreateNoteBody".into(),
            response: "NoteView".into(),
        }])
        .with_events(vec!["PartnerTyping".into(), "EmojiReceived".into()])
        .with_models(vec![
            CoupleCommand::model_schema(),
            EmojiAck::model_schema(),
            OkView::model_schema(),
            CoupleEvent::model_schema(),
            CreateNoteBody::model_schema(),
            NoteView::model_schema(),
        ])
}

/// UniFFI-friendly catalog row (mirrors `CommandSpec` for mobile/Python hosts).
#[cfg(feature = "uniffi")]
#[derive(uniffi::Record, Debug, Clone)]
pub struct CommandInfo {
    pub name: String,
    pub reply: String,
}

#[cfg(feature = "uniffi")]
#[derive(Debug, Clone, uniffi::Error, thiserror::Error)]
#[uniffi(flat_error)]
pub enum BindError {
    #[error("{reason}")]
    Failed { reason: String },
}

#[cfg(feature = "uniffi")]
impl From<wire::WireError> for BindError {
    fn from(value: wire::WireError) -> Self {
        Self::Failed {
            reason: value.to_string(),
        }
    }
}

#[cfg(feature = "uniffi")]
#[uniffi::export]
pub fn list_couple_commands() -> Vec<CommandInfo> {
    couple_command_catalog()
        .into_iter()
        .map(|c| CommandInfo {
            name: c.name,
            reply: c.reply,
        })
        .collect()
}

#[cfg(feature = "uniffi")]
#[uniffi::export]
pub fn encode_emoji_ack_json(value: EmojiAck) -> Result<Vec<u8>, BindError> {
    Ok(encode_emoji_ack(value, wire::WireFormat::Json)?)
}

#[cfg(feature = "uniffi")]
#[uniffi::export]
pub fn decode_emoji_ack_json(bytes: Vec<u8>) -> Result<EmojiAck, BindError> {
    Ok(decode_emoji_ack(&bytes, wire::WireFormat::Json)?)
}
