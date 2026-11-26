use group_chat_contract::{GroupEvent, GroupServerFrame};

use crate::state::App;

pub fn send_message(app: &App, slug: &str, name: &str, body: String) -> (GroupServerFrame, GroupServerFrame) {
    let id = save(app, slug, name, &body).unwrap_or(0);
    let event = GroupServerFrame::Event {
        event: GroupEvent::MessagePosted {
            id,
            name: name.to_string(),
            body,
        },
    };
    let reply = GroupServerFrame::Ack {
        id: "send".into(),
        message_id: id,
    };
    (reply, event)
}

fn save(app: &App, slug: &str, name: &str, body: &str) -> Result<i64, ()> {
    let db = app.db.lock().map_err(|_| ())?;
    db.execute(
        "INSERT INTO messages (slug, name, body) VALUES (?1, ?2, ?3)",
        (slug, name, body),
    )
    .map_err(|_| ())?;
    Ok(db.last_insert_rowid())
}
