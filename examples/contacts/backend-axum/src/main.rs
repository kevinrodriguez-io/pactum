//! Axum host for contacts using `pactum-axum` compile-time typed routes and extractors.

use std::sync::{Arc, Mutex};

use axum::extract::{Path, State};
use axum::Router;
use contacts_contract::{
    contract_openapi_json, ops, ContactListView, ContactView, OkView,
};
use pactum_axum::{OpInput, PactumError, PactumRouterExt};
use rusqlite::Connection;
use tower_http::cors::CorsLayer;

#[derive(Clone)]
struct App {
    db: Arc<Mutex<Connection>>,
}

#[tokio::main]
async fn main() {
    let port = std::env::var("PORT").unwrap_or_else(|_| "3105".into());
    let path = std::env::var("SQLITE_PATH").unwrap_or_else(|_| "contacts.sqlite".into());
    let db = Connection::open(&path).expect("sqlite");
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS contacts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            handle TEXT NOT NULL,
            full_name TEXT NOT NULL,
            reach_at TEXT NOT NULL,
            tags TEXT NOT NULL
        );",
    )
    .expect("schema");

    let app = App {
        db: Arc::new(Mutex::new(db)),
    };

    let router = Router::new()
        .pactum_route::<ops::ListContacts, _, _>(list_contacts)
        .pactum_route::<ops::CreateContact, _, _>(create_contact)
        .pactum_route::<ops::DeleteContact, _, _>(delete_contact)
        .pactum_openapi("/openapi.json", contract_openapi_json)
        .layer(CorsLayer::permissive())
        .with_state(app);

    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}"))
        .await
        .expect("bind");
    println!("contacts axum on {port}");
    axum::serve(listener, router).await.expect("serve");
}

async fn list_contacts(State(app): State<App>) -> Result<ContactListView, PactumError> {
    let db = app.db.lock().expect("db");
    let mut stmt = db
        .prepare("SELECT id, handle, full_name, reach_at, tags FROM contacts ORDER BY id")
        .expect("sql");
    let contacts = stmt
        .query_map([], |row| {
            let tags_raw: String = row.get(4)?;
            let tags: Vec<String> = serde_json::from_str(&tags_raw).unwrap_or_default();
            Ok(ContactView {
                id: row.get(0)?,
                handle: row.get(1)?,
                full_name: row.get(2)?,
                reach_at: row.get(3)?,
                tags,
            })
        })
        .expect("query")
        .collect::<Result<Vec<_>, _>>()
        .expect("rows");

    Ok(ContactListView { contacts })
}

async fn create_contact(
    State(app): State<App>,
    OpInput { body: input, .. }: OpInput<ops::CreateContact>,
) -> Result<ContactView, PactumError> {
    let tags_json = serde_json::to_string(&input.tags).unwrap_or_else(|_| "[]".into());
    let db = app.db.lock().expect("db");
    db.execute(
        "INSERT INTO contacts (handle, full_name, reach_at, tags) VALUES (?1, ?2, ?3, ?4)",
        (
            &input.handle,
            &input.full_name,
            &input.reach_at,
            &tags_json,
        ),
    )
    .expect("insert");
    let id = db.last_insert_rowid();

    Ok(ContactView {
        id,
        handle: input.handle,
        full_name: input.full_name,
        reach_at: input.reach_at,
        tags: input.tags,
    })
}

async fn delete_contact(
    State(app): State<App>,
    Path(id): Path<i64>,
) -> Result<OkView, PactumError> {
    let db = app.db.lock().expect("db");
    let deleted = db
        .execute("DELETE FROM contacts WHERE id = ?1", [id])
        .expect("delete");
    Ok(OkView { ok: deleted > 0 })
}
