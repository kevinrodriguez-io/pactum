//! Multi-user todo contract. The host owns users, rows, and HTTP.

use serde::{Deserialize, Serialize};
use wire::{export, WireModel};

#[cfg(feature = "uniffi")]
wire::setup_uniffi!();

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserBody {
    #[norm(trim, lowercase)]
    #[check(email)]
    pub email: String,
    #[norm(trim)]
    #[check(string(min = 1, max = 80))]
    pub display_name: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(rename_all = "camelCase")]
pub struct UserView {
    pub id: i64,
    pub email: String,
    pub display_name: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct UserListView {
    #[check(nested)]
    pub users: Vec<UserView>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(rename_all = "camelCase")]
#[constraint(
    self.priority != "high" || self.due_date.is_some(),
    code = "DUE_DATE_REQUIRED",
    field = "due_date",
    reason = "a high priority todo needs a due date"
)]
pub struct CreateTodoBody {
    #[norm(trim)]
    #[check(string(min = 1, max = 200))]
    pub title: String,
    #[check(one_of("low", "medium", "high"))]
    pub priority: String,
    #[check(date(ymd))]
    pub due_date: Option<String>,
    #[norm(trim)]
    #[check(string(max = 2000))]
    pub notes: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTodoBody {
    #[norm(trim)]
    #[check(string(min = 1, max = 200))]
    pub title: String,
    pub completed: bool,
    #[check(one_of("low", "medium", "high"))]
    pub priority: String,
    #[check(date(ymd))]
    pub due_date: Option<String>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(rename_all = "camelCase")]
pub struct TodoView {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub completed: bool,
    pub priority: String,
    pub due_date: Option<String>,
    pub notes: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct TodoListView {
    #[check(nested)]
    pub todos: Vec<TodoView>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
pub struct ErrorView {
    pub code: String,
    pub reason: String,
}
