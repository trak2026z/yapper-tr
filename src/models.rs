use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus::stores::{Store, store};
// use serde::Deserialize;
// use serde::Serialize;
use uuid::Uuid;

#[derive(PartialEq, Clone, Debug)]
pub struct Message {
    pub author: String,
    pub contents: String,
}

#[derive(Store, Debug)]
pub struct Channel {
    pub uuid: Uuid,
    pub name: String,
    pub messages: Option<Store<Vec<Message>>>,
}

#[derive(Store, Debug)]
pub struct Server {
    pub uuid: Uuid,
    pub name: String,
    pub channels: Option<Vec<Store<Channel>>>,
    pub selected_channel_uuid: Option<Uuid>,
    pub invite_code: Option<String>,
}

#[derive(Store, Debug)]
pub struct Person {
    pub uuid: Uuid,
    pub name: String,
}

#[derive(Default, Debug, Clone)]
pub enum View {
    #[default]
    Loading,
    CreateServer,
    Server(Store<Server>),
}

#[derive(Store, Debug, Default)]
pub struct AppState {
    pub servers: Vec<Store<Server>>,
    pub people: HashMap<Uuid, Person>,
    pub current_view: View,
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
        if let View::Server(server) = *self.current_view().read() {
            return Some(server);
        };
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
        if let Some(server) = self.get_server(uuid) {
            self.current_view().set(View::Server(server));
        }
    }
}
