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
