use axum::extract::ws::{Message, WebSocket};
use axum::extract::{Path, State, WebSocketUpgrade};
use axum::response::IntoResponse;
use group_chat_contract::{
    decode_group_command, encode_group_server_frame, GroupCommand, GroupServerFrame,
};
use tokio::sync::broadcast;
use wire::{peek_string_field, WireFormat};

use super::{join_group, leave_group, send_message, toggle_pin};
use crate::state::{App, RoomPacket};

pub async fn socket(
    ws: WebSocketUpgrade,
    Path(slug): Path<String>,
    State(app): State<App>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| session(socket, slug, app))
}

async fn session(mut socket: WebSocket, slug: String, app: App) {
    let (tx, mut rx) = room(&app, &slug);
    let mut name = String::new();
    loop {
        tokio::select! {
            incoming = socket.recv() => {
                let Some(Ok(frame)) = incoming else { break };
                let (bytes, format) = match frame {
                    Message::Text(text) => (text.as_bytes().to_vec(), WireFormat::Json),
                    Message::Binary(bytes) => {
                        let fmt = if bytes.first() == Some(&b'{') {
                            WireFormat::Json
                        } else {
                            WireFormat::Binary
                        };
                        (bytes.to_vec(), fmt)
                    }
                    Message::Close(_) => break,
                    _ => continue,
                };
                let command = match decode_group_command(&bytes, format) {
                    Ok(cmd) => cmd,
                    Err(err) => {
                        let id = peek_string_field(&bytes, format, "id")
                            .ok()
                            .flatten()
                            .unwrap_or_else(|| "decode".to_string());
                        let err_frame = GroupServerFrame::Error {
                            id,
                            reason: format!("{}: {}", err.code(), err.reason()),
                        };
                        let _ = socket.send(ws_message(frame_bytes(err_frame, format), format)).await;
                        continue;
                    }
                };
                let (reply, event) = match command {
                    GroupCommand::JoinGroup { name: member } => {
                        let (next, reply, event) = join_group::join_group(member);
                        name = next;
                        (reply, Some(event))
                    }
                    GroupCommand::SendGroupMessage { body } => {
                        let (reply, event) = send_message::send_message(&app, &slug, &name, body);
                        (reply, Some(event))
                    }
                    GroupCommand::TogglePin { message_id } => {
                        let (reply, event) = toggle_pin::toggle_pin(&app, message_id);
                        (reply, Some(event))
                    }
                    GroupCommand::LeaveGroup => {
                        let (reply, event) = leave_group::leave_group(name.clone());
                        (reply, Some(event))
                    }
                };
                if let Some(event) = event {
                    let _ = tx.send((frame_bytes(event, format), format));
                }
                let _ = socket.send(ws_message(frame_bytes(reply, format), format)).await;
            }
            event = rx.recv() => {
                let Ok((bytes, format)) = event else { continue };
                let _ = socket.send(ws_message(bytes, format)).await;
            }
        }
    }
    if !name.is_empty() {
        let (_, event) = leave_group::leave_group(name);
        let _ = tx.send((frame_bytes(event, WireFormat::Json), WireFormat::Json));
    }
}

fn room(
    app: &App,
    slug: &str,
) -> (
    broadcast::Sender<RoomPacket>,
    broadcast::Receiver<RoomPacket>,
) {
    let mut rooms = app.rooms.lock().expect("rooms");
    let tx = rooms
        .entry(slug.to_string())
        .or_insert_with(|| broadcast::channel(64).0);
    let rx = tx.subscribe();
    (tx.clone(), rx)
}

fn frame_bytes(frame: GroupServerFrame, format: WireFormat) -> Vec<u8> {
    encode_group_server_frame(frame, format).unwrap_or_default()
}

fn ws_message(bytes: Vec<u8>, format: WireFormat) -> Message {
    match format {
        WireFormat::Json => Message::Text(String::from_utf8_lossy(&bytes).into_owned().into()),
        WireFormat::Binary => Message::Binary(bytes.into()),
    }
}
