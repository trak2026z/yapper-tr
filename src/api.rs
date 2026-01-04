use dioxus::{
    fullstack::{
        Form, WebSocketOptions, Websocket,
        response::{IntoResponse, Response},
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
    SendMessage {
        server: Uuid,
        channel: Uuid,
        contents: String,
    },
}

#[derive(Serialize, Deserialize, Debug)]
pub enum ServerEvent {
    Uppercase(String),
    UpdateServerList(Vec<Server>),
    NewMessage {
        server: Uuid,
        channel: Uuid,
        contents: String,
    },
    UpdateChannelList {
        server: Uuid,
        channels: Vec<Channel>,
    },
}

#[get("/api/ws")]
pub async fn websocket(options: WebSocketOptions) -> Result<Websocket<ClientEvent, ServerEvent>> {
    Ok(options.on_upgrade(async move |socket| {
        use crate::server;
        server::websocket_loop(socket).await;
    }))
}

#[derive(Deserialize, Serialize)]
struct RegisterRequest {
    pub username: String,
    pub password: String,
}

#[post("/register")]
pub async fn register(Form(req): Form<RegisterRequest>) -> Result<()> {
    use crate::server::SERVER_STATE;
    let server_state = SERVER_STATE.clone();
    let hash = bcrypt::hash(req.password, 10)?;
    sqlx::query!(
        "INSERT INTO users (username, display_name, passwd) VALUES ($1, $2, $3)",
        req.username,
        req.username,
        hash
    )
    .execute(&server_state.db)
    .await?;
    Ok(())
}

#[derive(Deserialize, Serialize)]
struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize, Serialize)]
enum LoginResponse {
    Ok,
    Nah,
}

#[post("/login")]
pub async fn login(Form(req): Form<LoginRequest>) -> Result<Response> {
    use crate::server::SERVER_STATE;
    use axum::{http::header::SET_COOKIE, response::AppendHeaders};
    let server_state = SERVER_STATE.clone();
    let row = sqlx::query!("SELECT passwd FROM users WHERE username = $1", req.username)
        .fetch_one(&server_state.db)
        .await?;
    let passwd_ok = bcrypt::verify(req.password, &row.passwd)?;
    if passwd_ok {
        Ok(AppendHeaders([(SET_COOKIE, "lol")]).into_response())
    } else {
        Ok(().into_response())
    }
}
