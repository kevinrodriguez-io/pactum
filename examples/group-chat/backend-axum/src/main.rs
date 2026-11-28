//! Axum host for group chat. Uses the typed `Endpoint` enum exported by `group_chat_contract`.

mod handlers;
mod state;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::http::header;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use group_chat_contract::{contract_openapi_json, Endpoint};
use rusqlite::Connection;
use tower_http::cors::CorsLayer;

use crate::state::App;

#[tokio::main]
async fn main() {
    let port = std::env::var("PORT").unwrap_or_else(|_| "3103".into());
    let path = std::env::var("SQLITE_PATH").unwrap_or_else(|_| "group-chat.sqlite".into());
    let db = Connection::open(&path).expect("sqlite");
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS groups (
            slug TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            topic TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS messages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            slug TEXT NOT NULL,
            name TEXT NOT NULL,
            body TEXT NOT NULL,
            pinned INTEGER NOT NULL DEFAULT 0
        );",
    )
    .expect("schema");

    let app = App {
        db: Arc::new(Mutex::new(db)),
        rooms: Arc::new(Mutex::new(HashMap::new())),
    };

    let router = Router::new()
        .route("/api/catalog", get(handlers::catalog))
        .route("/openapi.json", get(openapi_spec))
        .route("/ws/groups/{slug}", get(handlers::socket))
        .route(
            Endpoint::ListGroups.path(),
            get(handlers::list_groups).post(handlers::create_group),
        )
        .layer(CorsLayer::permissive())
        .with_state(app);
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}"))
        .await
        .expect("bind");
    println!("group-chat axum on {port}");
    axum::serve(listener, router).await.expect("serve");
}

async fn openapi_spec() -> impl IntoResponse {
    let spec = contract_openapi_json().expect("openapi");
    ([(header::CONTENT_TYPE, "application/json")], spec)
}
