use std::ops::Deref;
use std::sync::{LazyLock, Mutex};

use dioxus::prelude::*;
use dioxus::stores::{Store, store};
use fake::faker::name::de_de::Name;
use fake::{Dummy, Fake, Faker, faker::lorem::fr_fr::*};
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

#[derive(Store, Debug)]
pub struct Server {
    pub uuid: Uuid,
    pub name: String,
    pub channels: Option<Vec<Store<Channel>>>,
    pub selected_channel_uuid: Option<Uuid>,
}

#[derive(Store, Debug, Default)]
pub struct AppState {
    pub servers: Vec<Store<Server>>,
    pub current_server_uuid: Option<Uuid>,
}

impl AppState {
    pub fn new() -> Self {
        info!("AppState::new()");
        Self::default()
    }
}

#[store(pub)]
impl<Lens> Store<Server, Lens> {
    fn current_channel(&self) -> Option<Store<Channel>> {
        if let Some(channels) = &*self.channels().read() {
            for channel in channels {
                if Some(*channel.uuid().read()) == *self.selected_channel_uuid().read() {
                    return Some(channel.clone());
                }
            }
        }

        None
    }

    fn get_channel(&self, id: Uuid) -> Option<Store<Channel>> {
        if let Some(channels) = &*self.channels().read() {
            for channel in channels {
                if *channel.uuid().read() == id {
                    return Some(channel.clone());
                }
            }
        }

        None
    }

    fn focus_channel(&mut self, uuid: Uuid) {
        self.selected_channel_uuid().set(Some(uuid));
    }
}

#[store(pub)]
impl<Lens> Store<AppState, Lens> {
    fn current_server(&self) -> Option<Store<Server>> {
        for server in self.servers().read().iter() {
            if Some(*server.uuid().read()) == *self.current_server_uuid().read() {
                return Some(Store::clone(server));
            }
        }
        return None;
    }

    fn get_server(&self, uuid: Uuid) -> Option<Store<Server>> {
        for server in self.servers().read().iter() {
            if *server.uuid().read() == uuid {
                return Some(Store::clone(server));
            }
        }
        return None;
    }

    fn focus_server(&mut self, uuid: Uuid) {
        self.current_server_uuid().set(Some(uuid));
    }
}
