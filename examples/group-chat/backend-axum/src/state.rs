use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;
use tokio::sync::broadcast;
use wire::WireFormat;

pub type RoomPacket = (Vec<u8>, WireFormat);
pub type RoomMap = Arc<Mutex<HashMap<String, broadcast::Sender<RoomPacket>>>>;

#[derive(Clone)]
pub struct App {
    pub db: Arc<Mutex<Connection>>,
    pub rooms: RoomMap,
}
