//! Group chat contract shared by Axum and every client.

use serde::{Deserialize, Serialize};
use wire::{contract, export, WireModel};

#[cfg(feature = "uniffi")]
wire::setup_uniffi!();

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(rename_all = "camelCase")]
pub struct CreateGroupBody {
    #[norm(trim, lowercase)]
    #[check(string(min = 2, max = 32), slug)]
    pub slug: String,
    #[norm(trim)]
    #[check(string(min = 1, max = 80))]
    pub title: String,
    #[norm(trim)]
    #[check(string(max = 200))]
    pub topic: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct GroupView {
    pub slug: String,
    pub title: String,
    pub topic: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct GroupListView {
    #[check(nested)]
    pub groups: Vec<GroupView>,
}

#[export(reply_enum = GroupReply)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(tag = "command", rename_all = "camelCase")]
pub enum GroupCommand {
    #[reply(GroupJoinedView)]
    #[serde(rename_all = "camelCase")]
    JoinGroup {
        #[norm(trim)]
        #[check(string(min = 1, max = 40))]
        name: String,
    },
    #[reply(GroupMessageAck)]
    #[serde(rename_all = "camelCase")]
    SendGroupMessage {
        #[norm(trim)]
        #[check(string(min = 1, max = 2000))]
        body: String,
    },
    #[reply(OkView)]
    #[serde(rename_all = "camelCase")]
    TogglePin {
        #[check(number(min = 1))]
        message_id: i64,
    },
    #[reply(OkView)]
    LeaveGroup,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct GroupJoinedView {
    pub member: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct GroupMessageAck {
    pub message_id: i64,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct OkView {
    pub ok: bool,
}

#[export]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, WireModel)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum GroupEvent {
    #[serde(rename_all = "camelCase")]
    MemberJoined { name: String },
    #[serde(rename_all = "camelCase")]
    MessagePosted {
        id: i64,
        name: String,
        body: String,
    },
    #[serde(rename_all = "camelCase")]
    MessagePinChanged { id: i64, pinned: bool },
    #[serde(rename_all = "camelCase")]
    MemberLeft { name: String },
}

#[export]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, WireModel)]
#[serde(tag = "frame", rename_all = "camelCase")]
pub enum GroupServerFrame {
    Joined { id: String, member: String },
    #[serde(rename_all = "camelCase")]
    Ack { id: String, message_id: i64 },
    Ok { id: String },
    Event { event: GroupEvent },
    Error { id: String, reason: String },
}

contract! {
    name: "group-chat",
    commands: [GroupCommand],
    events: [GroupEvent],
    operations: [
        list_groups() -> GroupListView @ GET "/api/groups" = 200,
        create_group(CreateGroupBody) -> GroupView @ POST "/api/groups" = 201,
    ],
    models: [
        CreateGroupBody,
        GroupView,
        GroupListView,
        GroupJoinedView,
        GroupMessageAck,
        OkView,
        GroupReply,
        GroupServerFrame,
    ],
}
