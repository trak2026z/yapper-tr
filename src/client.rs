use crate::api::{ClientEvent, ServerEvent};
use crate::models::*;
use crate::models::{self, AppStateStoreImplExt};
use dioxus::fullstack::UseWebsocket;
use dioxus::prelude::*;

pub async fn client_loop(
    app: Store<AppState>,
    mut socket: UseWebsocket<ClientEvent, ServerEvent>,
    mut session: Signal<String>,
) {
    loop {
        let msg = match socket.recv().await {
            Ok(msg) => msg,
            Err(err) => {
                error!("Websocket recv error: {err}");
                info!("Reconnecting...");
                socket.connect().await;
                continue;
            }
        };

        info!("Server message: {:?}", &msg);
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
                            invite_code: None,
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
                author_name,
                contents,
            } => {
                if let Some(server) = app.get_server(server) {
                    if let Some(channel) = server.get_channel(channel) {
                        if let Some(messages) = &mut *channel.messages().write() {
                            messages.push(models::Message {
                                author: author_name,
                                contents,
                            });
                        }
                    }
                }
            }
            ServerEvent::ServerJoined(server) => {
                let value = Store::new(Server {
                    uuid: server.uuid,
                    name: server.name,
                    channels: None,
                    selected_channel_uuid: None,
                    invite_code: None,
                });
                app.servers().push(value);
                app.current_view().set(View::Server(value));
            }
            ServerEvent::ChannelCreated {
                server_id,
                channel_name,
                channel_id,
            } => {
                if let Some(server) = app.get_server(server_id) {
                    let mut channels = server.channels();
                    let mut channels = channels.write();
                    if let Some(channels) = &mut *channels {
                        channels.push(Store::new(Channel {
                            uuid: channel_id,
                            name: channel_name,
                            messages: None,
                        }));
                    }
                }
            }
            ServerEvent::UpdateChannelMessages {
                server,
                channel,
                messages,
            } => {
                if let Some(server) = app.get_server(server) {
                    if let Some(channel) = server.get_channel(channel) {
                        channel.messages().set(Some(Store::new(
                            messages
                                .into_iter()
                                .map(|m| models::Message {
                                    author: m.author,
                                    contents: m.contents,
                                })
                                .collect(),
                        )));
                    }
                }
            }
            ServerEvent::InviteCreated { server, code } => {
                if let Some(server) = app.get_server(server) {
                    server.invite_code().set(Some(code));
                }
            }
            ServerEvent::SessionExpired => {
                session.clear();
            }
        }
    }
}
