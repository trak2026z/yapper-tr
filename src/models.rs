use std::ops::Deref;
use std::sync::{LazyLock, Mutex};

use dioxus::prelude::*;
use dioxus::stores::{store, Store};
use fake::faker::name::de_de::Name;
use fake::{faker::lorem::fr_fr::*, Dummy, Fake, Faker};
// use serde::Deserialize;
// use serde::Serialize;
use uuid::{ContextV7, Timestamp, Uuid};

#[derive(Dummy, PartialEq, Clone, Debug)]
pub struct Message {
    #[dummy(faker = "Name()")]
    pub author: String,

    #[dummy(faker = "Sentence(3..30)")]
    pub contents: String,
}

#[derive(Store, Debug)]
pub struct Channel {
    pub uuid: Uuid,
    pub name: String,
    pub messages: Vec<Message>,
}

impl Channel {
    pub fn new() -> Self {
        Self {
            uuid: get_uuid(),
            name: Word().fake(),
            messages: vec![Faker.fake(), Faker.fake(), Faker.fake()],
        }
    }
}

#[derive(Store, Debug)]
pub struct Server {
    pub uuid: Uuid,
    pub name: String,
    pub channels: Vec<Store<Channel>>,
    pub selected_channel_uuid: Uuid,
}

impl Server {
    pub fn new() -> Self {
        let channels: Vec<_> = std::iter::repeat_with(|| Store::new(Channel::new()))
            .take(5)
            .collect();

        Self {
            selected_channel_uuid: *channels[0].uuid().read(),
            uuid: get_uuid(),
            name: "lol".to_string(),
            channels,
        }
    }
}

fn get_uuid() -> Uuid {
    static CONTEXT: LazyLock<Mutex<ContextV7>> = LazyLock::new(|| {
        let ctx = ContextV7::new();
        Mutex::new(ctx)
    });
    Uuid::new_v7(Timestamp::now(CONTEXT.lock().as_ref().unwrap().deref()))
}

#[derive(Store, Debug)]
pub struct AppState {
    pub servers: Vec<Store<Server>>,
    pub current_server_uuid: Option<Uuid>,
}

impl AppState {
    pub fn new() -> Self {
        info!("AppState::new()");
        let servers = vec![Store::new(Server::new())];
        let uuid = servers[0].read().uuid;
        Self {
            current_server_uuid: Some(uuid),
            servers,
        }
    }
}
