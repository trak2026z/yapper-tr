use std::sync::{Arc, LazyLock};

use dioxus::fullstack::TypedWebsocket;
use sqlx::{PgPool, migrate};

use crate::api::{Channel, ClientEvent, Server, ServerEvent};

pub struct ServerState {
    pub db: sqlx::Pool<sqlx::Postgres>,
}

impl ServerState {
    fn new() -> Self {
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL missing from env vars");
        let db = PgPool::connect_lazy(&url).unwrap();

        Self { db }
    }
}

pub const SERVER_STATE: LazyLock<Arc<ServerState>> = LazyLock::new(|| Arc::new(ServerState::new()));

pub async fn websocket_loop(mut socket: TypedWebsocket<ClientEvent, ServerEvent>) {
    use std::sync::Arc;

    use crate::server::SERVER_STATE;
    let server_state = Arc::clone(&SERVER_STATE);
    while let Ok(msg) = socket.recv().await {
        match msg {
            ClientEvent::TextInput(msg) => {
                _ = socket
                    .send(ServerEvent::Uppercase(msg.to_ascii_uppercase()))
                    .await;
            }
            ClientEvent::RequestMyServers => {
                let rows = sqlx::query!("SELECT id, name from servers")
                    .fetch_all(&server_state.db)
                    .await
                    .unwrap();
                let servers = rows
                    .into_iter()
                    .map(|r| Server {
                        uuid: r.id,
                        name: r.name,
                    })
                    .collect();
                _ = socket.send(ServerEvent::UpdateServerList(servers)).await;
            }
            ClientEvent::SendMessage {
                server,
                channel,
                contents,
            } => {
                _ = socket
                    .send(ServerEvent::NewMessage {
                        server,
                        channel,
                        contents,
                    })
                    .await;
            }
            ClientEvent::RequestChannels { server } => {
                let channels =
                    sqlx::query!("SELECT id, name FROM channels WHERE server_id = $1", server)
                        .fetch_all(&server_state.db)
                        .await
                        .unwrap();

                let channels = channels
                    .into_iter()
                    .map(|c| Channel {
                        uuid: c.id,
                        name: c.name,
                    })
                    .collect();

                _ = socket
                    .send(ServerEvent::UpdateChannelList { server, channels })
                    .await
                    .unwrap();
            }
        }
    }
}
