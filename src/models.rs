use dioxus::prelude::*;
use dioxus::stores::{store, Store};
use fake::faker::name::de_de::Name;
use fake::{faker::lorem::fr_fr::*, Dummy, Fake, Faker};
use uuid::{ContextV7, Timestamp, Uuid};

#[derive(Dummy, PartialEq, Clone)]
pub struct Message {
    #[dummy(faker = "Name()")]
    pub author: String,

    #[dummy(faker = "Sentence(3..30)")]
    pub contents: String,
}

#[derive(Store)]
pub struct Channel {
    pub uuid: Uuid,
    pub name: String,
    pub messages: Vec<Message>,
}

impl Channel {
    pub fn new() -> Self {
        Self {
            uuid: shit_uuid(),
            name: Word().fake(),
            messages: vec![
                Faker.fake(),
                Faker.fake(),
                Faker.fake(),
                Faker.fake(),
                Faker.fake(),
                Faker.fake(),
                Faker.fake(),
                Faker.fake(),
                Faker.fake(),
                Faker.fake(),
            ],
        }
    }
}

#[derive(Store)]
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
            uuid: shit_uuid(),
            name: "lol".to_string(),
            channels,
        }
    }
}

fn shit_uuid() -> Uuid {
    Uuid::new_v7(Timestamp::now(&ContextV7::new()))
}

#[derive(Store)]
pub struct AppState {
    pub servers: Vec<Store<Server>>,
    pub current_server_uuid: Option<Uuid>,
}

impl AppState {
    pub fn new() -> Self {
        let servers = vec![
            Store::new(Server::new()),
            Store::new(Server::new()),
            Store::new(Server::new()),
        ];
        let uuid = servers[0].read().uuid;
        Self {
            current_server_uuid: Some(uuid),
            servers,
        }
    }
}
