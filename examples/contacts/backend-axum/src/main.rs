//! Axum host for contacts. Uses the typed `Endpoint` enum exported by `contacts_contract`.

use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use axum::Router;
use contacts_contract::{
    contract_openapi_json, decode_create_contact_body, encode_contact_list_view,
    encode_contact_view, encode_ok_view, ContactListView, ContactView, Endpoint, ErrorView, OkView,
};
use rusqlite::Connection;
use tower_http::cors::CorsLayer;
use wire::WireFormat;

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
        .route(Endpoint::ListContacts.path(), get(list_contacts))
        .route(Endpoint::CreateContact.path(), post(create_contact))
        .route(Endpoint::DeleteContact.path(), delete(delete_contact))
        .route("/openapi.json", get(openapi_spec))
        .layer(CorsLayer::permissive())
        .with_state(app);
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}"))
        .await
        .expect("bind");
    println!("contacts axum on {port}");
    axum::serve(listener, router).await.expect("serve");
}

async fn openapi_spec() -> impl IntoResponse {
    let spec = contract_openapi_json().expect("openapi");
    ([(header::CONTENT_TYPE, "application/json")], spec)
}

async fn list_contacts(State(app): State<App>) -> impl IntoResponse {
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

    let bytes = encode_contact_list_view(ContactListView { contacts }, WireFormat::Json)
        .expect("encode");
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        bytes,
    )
}

async fn create_contact(State(app): State<App>, body: Bytes) -> impl IntoResponse {
    let input = match decode_create_contact_body(&body, WireFormat::Json) {
        Ok(v) => v,
        Err(err) => {
            let payload = serde_json::to_vec(&ErrorView {
                code: err.code().to_string(),
                reason: err.reason().to_string(),
                violations: err.violations().to_vec(),
            })
            .expect("json");
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                [(header::CONTENT_TYPE, "application/json")],
                payload,
            );
        }
    };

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

    let view = ContactView {
        id,
        handle: input.handle,
        full_name: input.full_name,
        reach_at: input.reach_at,
        tags: input.tags,
    };
    let bytes = encode_contact_view(view, WireFormat::Json).expect("encode");
    (
        StatusCode::CREATED,
        [(header::CONTENT_TYPE, "application/json")],
        bytes,
    )
}

async fn delete_contact(State(app): State<App>, Path(id): Path<i64>) -> impl IntoResponse {
    let db = app.db.lock().expect("db");
    let deleted = db
        .execute("DELETE FROM contacts WHERE id = ?1", [id])
        .expect("delete");
    let bytes = encode_ok_view(OkView { ok: deleted > 0 }, WireFormat::Json).expect("encode");
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        bytes,
    )
}
