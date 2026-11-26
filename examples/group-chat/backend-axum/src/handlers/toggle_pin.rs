use group_chat_contract::{GroupEvent, GroupServerFrame};

use crate::state::App;

pub fn toggle_pin(app: &App, message_id: i64) -> (GroupServerFrame, GroupServerFrame) {
    let pinned = flip(app, message_id);
    let event = GroupServerFrame::Event {
        event: GroupEvent::MessagePinChanged {
            id: message_id,
            pinned,
        },
    };
    let reply = GroupServerFrame::Ok { id: "pin".into() };
    (reply, event)
}

fn flip(app: &App, id: i64) -> bool {
    let db = app.db.lock().expect("db");
    let pinned: i64 = db
        .query_row("SELECT pinned FROM messages WHERE id = ?1", [id], |row| row.get(0))
        .unwrap_or(0);
    let next = if pinned == 0 { 1 } else { 0 };
    let _ = db.execute("UPDATE messages SET pinned = ?1 WHERE id = ?2", (next, id));
    next == 1
}
