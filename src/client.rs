use crate::api::{ClientEvent, ServerEvent};
use crate::models::*;
use crate::models::{self, AppStateStoreImplExt};
use dioxus::fullstack::UseWebsocket;
use dioxus::prelude::*;

pub async fn client_loop(app: Store<AppState>, mut socket: UseWebsocket<ClientEvent, ServerEvent>) {
    while let Ok(msg) = socket.recv().await {
        info!("Got response");
        match msg {
            ServerEvent::Uppercase(msg) => {
                info!("Uppercase: {}", msg);
            }
            ServerEvent::UpdateServerList(servers) => {
                info!("Got {} servers", servers.len());
                let servers = servers
                    .into_iter()
                    .map(|server| {
                        Store::new(models::Server {
                            uuid: server.uuid,
                            name: server.name,
                            channels: Default::default(),
                            selected_channel_uuid: None,
                        })
                    })
                    .collect();
                app.servers().set(servers);
            }
            ServerEvent::UpdateChannelList { server, channels } => {
                if let Some(server) = app.get_server(server) {
                    let channels = channels
                        .into_iter()
                        .map(|s| {
                            Store::new(Channel {
                                uuid: s.uuid,
                                name: s.name,
                                messages: Default::default(),
                            })
                        })
                        .collect();
                    server.channels().set(Some(channels))
                }
            }
            ServerEvent::NewMessage {
                server,
                channel,
                contents,
            } => {
                if let Some(server) = app.get_server(server) {
                    if let Some(channel) = server.get_channel(channel) {
                        channel.messages().push(Message {
                            author: "Rokugungi".to_string(),
                            contents,
                        })
                    }
                }
            }
        }
    }
}
