use std::collections::HashMap;

use tokio::sync::RwLock;
use uuid::Uuid;

use crate::models::Server;

#[derive(Default)]
pub struct ServerState {
    pub servers: RwLock<HashMap<Uuid, RwLock<Server>>>,
}
