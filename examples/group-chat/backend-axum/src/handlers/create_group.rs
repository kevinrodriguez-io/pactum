use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use group_chat_contract::{decode_create_group_body, encode_group_view, GroupView};
use wire::WireFormat;

use crate::state::App;

pub async fn create_group(State(app): State<App>, body: axum::body::Bytes) -> impl IntoResponse {
    let parsed = match decode_create_group_body(&body, WireFormat::Json) {
        Ok(value) => value,
        Err(error) => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(serde_json::json!({
                    "code": error.code(),
                    "reason": error.reason(),
                })),
            )
                .into_response();
        }
    };
    let db = app.db.lock().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
    let Ok(db) = db else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    if db
        .execute(
            "INSERT INTO groups (slug, title, topic) VALUES (?1, ?2, ?3)",
            (&parsed.slug, &parsed.title, &parsed.topic),
        )
        .is_err()
    {
        return StatusCode::CONFLICT.into_response();
    }
    let view = GroupView {
        slug: parsed.slug,
        title: parsed.title,
        topic: parsed.topic,
    };
    match encode_group_view(view, WireFormat::Json) {
        Ok(bytes) => (StatusCode::CREATED, bytes).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
