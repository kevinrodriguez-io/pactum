use axum::Json;

pub async fn catalog() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "commands": group_chat_contract::group_command_catalog(),
    }))
}
