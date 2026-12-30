//! Multi-user todo contract. The host owns users, rows, and HTTP.

use serde::{Deserialize, Serialize};
use pactum::{contract, export, Model};

pub mod logic;
pub use logic::*;

#[cfg(feature = "boltffi")]
pactum::setup_boltffi!();

#[export(feature = "server")]
pub trait UserStore {
    async fn email_available(&self, email: &str) -> Result<bool, pactum::Error>;
}

#[export(
    scope(server, resolver = UserStore, feature = "server"),
    scope(client, feature = "client")
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserBody {
    #[norm(trim, lowercase)]
    #[check(
        email,
        resolve(
            server::email_available,
            code = "EMAIL_TAKEN",
            reason = "an account with this email already exists"
        )
    )]
    pub email: String,
    #[norm(trim)]
    #[check(string(min = 1, max = 80), client(string(min = 2)))]
    pub display_name: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct UserView {
    pub id: i64,
    pub email: String,
    pub display_name: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct UserListView {
    #[check(nested)]
    pub users: Vec<UserView>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
#[constraint(
    self.priority != "high" || self.due_date.is_some(),
    code = "DUE_DATE_REQUIRED",
    field = "dueDate",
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct TodoListView {
    #[check(nested)]
    pub todos: Vec<TodoView>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct ErrorView {
    pub code: String,
    pub reason: String,
}

contract! {
    name: "todos",
    operations: [
        list_users() -> UserListView @ GET "/api/users" = 200,
        create_user(CreateUserBody) -> UserView @ POST "/api/users" = 201,
        list_todos() -> TodoListView @ GET "/api/users/{user_id}/todos" = 200,
        create_todo(CreateTodoBody) -> TodoView @ POST "/api/users/{user_id}/todos" = 201,
    ],
    models: [
        CreateUserBody,
        UserView,
        UserListView,
        CreateTodoBody,
        UpdateTodoBody,
        TodoView,
        TodoListView,
        ErrorView,
    ],
}
