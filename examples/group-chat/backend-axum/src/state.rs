use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;
use tokio::sync::broadcast;

#[derive(Clone)]
pub struct App {
    pub db: Arc<Mutex<Connection>>,
    pub rooms: Arc<Mutex<HashMap<String, broadcast::Sender<Vec<u8>>>>>,
}
