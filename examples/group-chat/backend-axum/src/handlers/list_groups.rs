use axum::extract::State;
use axum::http::StatusCode;
use group_chat_contract::{encode_group_list_view, GroupListView, GroupView};
use wire::WireFormat;

use crate::state::App;

pub async fn list_groups(State(app): State<App>) -> Result<Vec<u8>, StatusCode> {
    let db = app.db.lock().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut stmt = db
        .prepare("SELECT slug, title, topic FROM groups ORDER BY slug")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let groups = stmt
        .query_map([], |row| {
            Ok(GroupView {
                slug: row.get(0)?,
                title: row.get(1)?,
                topic: row.get(2)?,
            })
        })
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    encode_group_list_view(GroupListView { groups }, WireFormat::Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
