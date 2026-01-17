use std::collections::HashMap;

use dioxus::{
    fullstack::{Lazy, TypedWebsocket},
    prelude::info,
};
use rand::{Rng, distr::Alphanumeric};
use sqlx::PgPool;
use tokio::sync::{
    RwLock,
    mpsc::{Sender, channel},
};
use uuid::Uuid;

use crate::api::{self, Channel, ClientEvent, Server, ServerEvent};

#[derive(Clone)]
pub struct SessionUser {
    pub user_id: Uuid,
    pub username: String,
}

#[derive(Debug)]
pub struct Session {
    pub tx: Sender<ServerEvent>,
}

pub struct ServerState {
    pub db: sqlx::Pool<sqlx::Postgres>,
    pub sessions: RwLock<HashMap<Uuid, Session>>,
}

impl ServerState {
    pub async fn new() -> Self {
        dbg!("ServerState::new");
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL missing from env vars");
        let db = PgPool::connect(&url).await.unwrap();
        sqlx::migrate!("./migrations").run(&db).await.unwrap();

        Self {
            db,
            sessions: Default::default(),
        }
    }
}

pub static SERVER_STATE: Lazy<ServerState> =
    Lazy::new(|| async move { dioxus::Ok(ServerState::new().await) });

pub async fn websocket_loop(
    mut socket: TypedWebsocket<ClientEvent, ServerEvent>,
    session: SessionUser,
) {
    let (tx, mut rx) = channel::<ServerEvent>(64);
    let tx2 = tx.clone();
    let state = &*SERVER_STATE;
    state
        .sessions
        .write()
        .await
        .insert(session.user_id, Session { tx: tx2 });

    assert!(state.sessions.read().await.contains_key(&session.user_id));

    loop {
        tokio::select! {
            Some(msg) = rx.recv() => {
                if let Err(err) = socket.send(msg).await {
                    info!("Websocket send error {err}");
                    break;
                };
            }
            result = socket.recv() => {
                match result {
                    Ok(msg) => handle_packet(&tx, &session, msg).await,
                    Err(_) => break,
                }
            }
        }
    }

    SERVER_STATE.sessions.write().await.remove(&session.user_id);
}

async fn handle_packet(
    tx: &Sender<ServerEvent>,
    // socket: &mut TypedWebsocket<ClientEvent, ServerEvent>,
    session: &SessionUser,
    msg: ClientEvent,
) {
    info!("Client message: {:?}", &msg);
    match msg {
        ClientEvent::TextInput(msg) => {
            _ = tx
                .send(ServerEvent::Uppercase(msg.to_ascii_uppercase()))
                .await;
        }
        ClientEvent::RequestMyServers => {
            let rows = sqlx::query!(
                "SELECT servers.id, servers.name from servers
                     LEFT JOIN server_members ON servers.id = server_members.server_id
                     WHERE server_members.user_id = $1",
                session.user_id
            )
            .fetch_all(&SERVER_STATE.db)
            .await
            .unwrap();
            let servers = rows
                .into_iter()
                .map(|r| Server {
                    uuid: r.id,
                    name: r.name,
                })
                .collect();
            _ = tx.send(ServerEvent::UpdateServerList(servers)).await;
        }
        ClientEvent::SendMessage {
            server,
            channel,
            mut contents,
        } => {
            if contents.is_empty() {
                return;
            }
            contents.shrink_to(300);
            sqlx::query!(
                "INSERT INTO messages(channel_id, author_id, content) VALUES ($1, $2, $3)",
                channel,
                session.user_id,
                contents
            )
            .execute(&SERVER_STATE.db)
            .await
            .unwrap();

            let msg = ServerEvent::NewMessage {
                server,
                channel,
                contents,
                author_name: session.username.clone(),
            };

            let members = sqlx::query!(
                "SELECT users.id FROM users LEFT JOIN server_members ON users.id = server_members.user_id LEFT JOIN servers ON servers.id = server_members.server_id WHERE servers.id = $1",
                server
            ).fetch_all(&SERVER_STATE.db).await.unwrap();

            let read_lock = SERVER_STATE.sessions.read().await;
            for member in members {
                if let Some(m) = read_lock.get(&member.id) {
                    _ = m.tx.send(msg.clone()).await;
                }
            }
        }
        ClientEvent::RequestChannels { server } => {
            let channels =
                sqlx::query!("SELECT id, name FROM channels WHERE server_id = $1", server)
                    .fetch_all(&SERVER_STATE.db)
                    .await
                    .unwrap();

            let channels = channels
                .into_iter()
                .map(|c| Channel {
                    uuid: c.id,
                    name: c.name,
                })
                .collect();

            _ = tx
                .send(ServerEvent::UpdateChannelList { server, channels })
                .await
                .unwrap();
        }
        ClientEvent::CreateServer { server_name } => {
            let row = sqlx::query!(
                "INSERT INTO servers (name) VALUES ($1) RETURNING id, name",
                server_name
            )
            .fetch_one(&SERVER_STATE.db)
            .await
            .unwrap();

            create_channel(row.id, "General", &SERVER_STATE.db).await;
            join_member(&SERVER_STATE.db, session.user_id, row.id).await;

            _ = tx
                .send(ServerEvent::ServerJoined(Server {
                    uuid: row.id,
                    name: row.name,
                }))
                .await;
        }
        ClientEvent::CreateChannel { server_id } => {
            let channel_name = "New channel";
            let id = create_channel(server_id, channel_name, &SERVER_STATE.db).await;
            let msg = ServerEvent::ChannelCreated {
                server_id,
                channel_name: channel_name.to_string(),
                channel_id: id,
            };

            let members = sqlx::query!(
                "SELECT users.id FROM users LEFT JOIN server_members ON users.id = server_members.user_id LEFT JOIN servers ON servers.id = server_members.server_id WHERE servers.id = $1",
                server_id
            ).fetch_all(&SERVER_STATE.db).await.unwrap();

            let read_lock = SERVER_STATE.sessions.read().await;
            for member in members {
                if let Some(m) = read_lock.get(&member.id) {
                    _ = m.tx.send(msg.clone()).await;
                }
            }
        }
        ClientEvent::RequestMessages { channel, server } => {
            let rows = sqlx::query!(
                "SELECT username, content
                     FROM channels LEFT JOIN messages ON messages.channel_id = channels.id
                     LEFT JOIN users ON users.id = messages.author_id WHERE channels.id = $1 AND channels.server_id = $2 ORDER BY messages.id LIMIT 100",
                channel, server
            )
            .fetch_all(&SERVER_STATE.db)
            .await
            .unwrap_or_default();

            let messages = rows
                .into_iter()
                .map(|row| api::Message {
                    author: row.username,
                    contents: row.content,
                })
                .collect();

            _ = tx
                .send(ServerEvent::UpdateChannelMessages {
                    server,
                    channel,
                    messages,
                })
                .await;
        }
        ClientEvent::CreateInvite { server_id } => {
            let code: String = rand::rng()
                .sample_iter(&Alphanumeric)
                .take(16)
                .map(char::from)
                .collect();

            sqlx::query!(
                "INSERT INTO invites (server_id, code) VALUES ($1, $2)",
                server_id,
                code
            )
            .execute(&SERVER_STATE.db)
            .await;

            _ = tx
                .send(ServerEvent::InviteCreated {
                    server: server_id,
                    code,
                })
                .await;
        }
        ClientEvent::JoinServer { invite_code } => {
            let row =
                sqlx::query!("SELECT server_id, name FROM invites LEFT JOIN servers on invites.server_id = servers.id WHERE code = $1", invite_code)
                    .fetch_optional(&SERVER_STATE.db)
                    .await
                    .unwrap();

            if let Some(row) = row {
                join_member(&SERVER_STATE.db, session.user_id, row.server_id).await;
                _ = tx
                    .send(ServerEvent::ServerJoined(Server {
                        uuid: row.server_id,
                        name: row.name,
                    }))
                    .await;
            }
        }
    }
}

async fn join_member(pool: &sqlx::Pool<sqlx::Postgres>, user_id: Uuid, server_id: Uuid) {
    sqlx::query!(
        "INSERT INTO server_members (user_id, server_id) VALUES ($1, $2)",
        user_id,
        server_id
    )
    .execute(pool)
    .await;
}

async fn create_channel(
    server_id: uuid::Uuid,
    channel_name: &str,
    db: &sqlx::Pool<sqlx::Postgres>,
) -> Uuid {
    let row = sqlx::query!(
        "INSERT INTO channels(server_id, name) VALUES ($1, $2) RETURNING id",
        server_id,
        channel_name
    )
    .fetch_one(db)
    .await
    .unwrap();

    return row.id;
}
