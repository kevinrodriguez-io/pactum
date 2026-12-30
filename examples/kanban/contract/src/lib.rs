//! Kanban board contract (HTTP + WebSocket). Shared across ASP.NET Core and React WASM (BoltFFI).

use serde::{Deserialize, Serialize};
use pactum::{contract, export, Model};

pub mod logic;

pub use kanban_logic::{assignee_handle, column_id, DOING_WIP_LIMIT};
pub use logic::*;

#[cfg(feature = "boltffi")]
pactum::setup_boltffi!();

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct CreateCardBody {
    #[norm(trim)]
    #[check(string(min = 1, max = 120))]
    pub title: String,
    #[check(rule = kanban_logic::column_id)]
    pub column: String,
    #[check(rule = kanban_logic::assignee_handle)]
    pub assignee: Option<String>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct CardView {
    pub id: i64,
    pub title: String,
    pub column: String,
    pub assignee: Option<String>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct CardListView {
    #[check(nested)]
    pub cards: Vec<CardView>,
}

#[export]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct OkView {
    pub ok: bool,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct ErrorView {
    pub code: String,
    pub reason: String,
}

#[export(reply_enum = BoardReply)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(tag = "command", rename_all = "camelCase")]
pub enum BoardCommand {
    #[reply(CardView)]
    #[serde(rename_all = "camelCase")]
    MoveCard {
        #[check(number(min = 1))]
        id: i64,
        #[check(rule = kanban_logic::column_id)]
        column: String,
    },
    #[reply(CardView)]
    #[serde(rename_all = "camelCase")]
    AssignCard {
        #[check(number(min = 1))]
        id: i64,
        #[check(rule = kanban_logic::assignee_handle)]
        assignee: Option<String>,
    },
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum BoardEvent {
    #[serde(rename_all = "camelCase")]
    CardCreated { card: CardView },
    #[serde(rename_all = "camelCase")]
    CardUpdated { card: CardView },
    #[serde(rename_all = "camelCase")]
    CardDeleted { id: i64 },
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(tag = "frame", rename_all = "camelCase")]
pub enum BoardServerFrame {
    #[serde(rename_all = "camelCase")]
    Event {
        #[serde(rename = "event")]
        payload: BoardEvent,
    },
    #[serde(rename_all = "camelCase")]
    Error { code: String, reason: String },
}

contract! {
    name: "kanban",
    commands: [BoardCommand],
    events: [BoardEvent],
    operations: [
        list_cards() -> CardListView @ GET "/api/cards" = 200,
        create_card(CreateCardBody) -> CardView @ POST "/api/cards" = 201,
        delete_card() -> OkView @ DELETE "/api/cards/{id}" = 200,
    ],
    models: [
        CreateCardBody,
        CardView,
        CardListView,
        OkView,
        ErrorView,
        BoardReply,
        BoardServerFrame,
    ],
}
