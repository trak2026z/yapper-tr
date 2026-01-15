use std::fmt::Display;

use dioxus::{
    fullstack::{
        WebSocketOptions, Websocket,
        serde::{Deserialize, Serialize},
    },
    prelude::*,
};
use uuid::Uuid;

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone)]
pub struct Channel {
    pub uuid: Uuid,
    pub name: String,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone)]
pub struct Server {
    pub uuid: Uuid,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub enum ClientEvent {
    TextInput(String),
    RequestMyServers,
    RequestChannels {
        server: Uuid,
    },
    RequestMessages {
        server: Uuid,
        channel: Uuid,
    },
    SendMessage {
        server: Uuid,
        channel: Uuid,
        contents: String,
    },
    CreateServer {
        server_name: String,
    },
    CreateChannel {
        server_id: Uuid,
    },
    CreateInvite {
        server_id: Uuid,
    },
    JoinServer {
        invite_code: String,
    },
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Message {
    pub author: String,
    pub contents: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ServerEvent {
    Uppercase(String),
    UpdateServerList(Vec<Server>),
    NewMessage {
        server: Uuid,
        channel: Uuid,
        author_name: String,
        contents: String,
    },
    UpdateChannelList {
        server: Uuid,
        channels: Vec<Channel>,
    },
    ServerJoined(Server),
    ChannelCreated {
        server_id: Uuid,
        channel_name: String,
        channel_id: Uuid,
    },
    UpdateChannelMessages {
        server: Uuid,
        channel: Uuid,
        messages: Vec<Message>,
    },
    InviteCreated {
        server: Uuid,
        code: String,
    },
}

#[derive(Debug)]
pub struct AwesomeError;

impl Display for AwesomeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "bad session whatever")
    }
}

#[get("/api/ws?session")]
pub async fn websocket(
    session: String,
    options: WebSocketOptions,
) -> Result<Websocket<ClientEvent, ServerEvent>> {
    use crate::server::SERVER_STATE;

    let user = sqlx::query!(
        "SELECT users.username, users.id as id FROM users LEFT JOIN sessions ON sessions.user_id = users.id WHERE sessions.session_token = $1",
        session
    ).fetch_optional(&SERVER_STATE.db).await?;

    if let Some(user) = user {
        use crate::server::SessionUser;

        let session = SessionUser {
            user_id: user.id,
            username: user.username,
        };

        Ok(options.on_upgrade(async move |socket| {
            use crate::server;
            server::websocket_loop(socket, session).await;
        }))
    } else {
        todo!()
    }
}

#[derive(Deserialize, Serialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize, Serialize)]
pub enum RegisterResponse {
    Ok,
    UsernameTaken,
}

#[post("/register")]
// #[server]
pub async fn register(req: RegisterRequest) -> Result<RegisterResponse> {
    use crate::server::SERVER_STATE;
    let server_state = &*SERVER_STATE;
    let hash = bcrypt::hash(req.password, 10)?;
    sqlx::query!(
        "INSERT INTO users (username, display_name, passwd) VALUES ($1, $2, $3)",
        req.username,
        req.username,
        hash
    )
    .execute(&server_state.db)
    .await?;
    Ok(RegisterResponse::Ok)
}

#[derive(Deserialize, Serialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize, Serialize)]
pub enum LoginResponse {
    Ok { session: String },
    Nah,
}

#[post("/login")]
// #[server]
pub async fn login(req: LoginRequest) -> Result<LoginResponse> {
    use crate::server::SERVER_STATE;
    let server_state = &*SERVER_STATE;
    let row = sqlx::query!(
        "SELECT id, passwd FROM users WHERE username = $1",
        req.username
    )
    .fetch_one(&server_state.db)
    .await?;
    let passwd_ok = bcrypt::verify(req.password, &row.passwd)?;
    if passwd_ok {
        use rand::{Rng, distr::Alphanumeric};

        let session: String = rand::rng()
            .sample_iter(&Alphanumeric)
            .take(255)
            .map(char::from)
            .collect();

        sqlx::query!(
            "INSERT INTO sessions (user_id, session_token, expires_at) VALUES ($1, $2, NOW() + interval '10 days')",
            row.id,
            session
        )
        .execute(&server_state.db)
        .await?;

        Ok(LoginResponse::Ok { session })
    } else {
        Ok(LoginResponse::Nah)
    }
}

#[post("/logout")]
// #[server]
pub async fn logout(session: String) -> Result<()> {
    use crate::server::SERVER_STATE;
    let server_state = &*SERVER_STATE;
    sqlx::query!("DELETE FROM sessions WHERE session_token = $1", session)
        .execute(&server_state.db)
        .await?;
    Ok(())
}
