pub mod channels;
pub mod chat;
pub mod servers;

use crate::api::ClientEvent;
use crate::api::LoginRequest;
use crate::api::RegisterRequest;
use crate::client::client_loop;
use crate::components::channels::ChannelListContainer;
use crate::components::chat::MessageArea;
use crate::components::servers::CreateServer;
use crate::components::servers::ServerList;
use crate::models::AppStateStoreImplExt;
use crate::{api, models::*};
use dioxus::fullstack::{WebSocketOptions, use_websocket};
use dioxus::prelude::*;
use dioxus_sdk::storage::LocalStorage;
use dioxus_sdk::storage::use_synced_storage;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/styling/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[component]
pub fn RainbowPanel(children: Element) -> Element {
    rsx! {
        div { class: "min-h-screen w-full bg-linear-to-r from-red-400 to-green-500 flex flex-col items-center justify-center p-4",
            div { class: "w-full max-w-md bg-black shadow-2xl p-8", {children} }
        }
    }
}

#[component]
pub fn TextInput(placeholder: String, value: Signal<String>, password: bool) -> Element {
    rsx! {
        div { class: "space-y-2",
            label { class: "block text-sm font-medium text-gray-300 mb-2", {placeholder.clone()} }
            input {
                class: "w-full px-4 py-3 bg-gray-700 border border-gray-600 text-white placeholder-gray-400",
                r#type: if !password { "text" } else { "password" },
                placeholder,
                required: true,
                oninput: move |e| value.set(e.value()),
            }
        }
    }
}

#[component]
pub fn Register(
    onregister: EventHandler<RegisterRequest>,
    onlogin: EventHandler<LoginRequest>,
) -> Element {
    let username = use_signal(String::new);
    let password = use_signal(String::new);
    rsx!(
        RainbowPanel {
            h1 { class: "text-3xl font-bold text-orange-400 mb-8", "Login or Create Account" }
            form {
                class: "space-y-6",
                onsubmit: move |e| {
                    e.prevent_default();
                },

                TextInput {
                    placeholder: "Username",
                    value: username,
                    password: false,
                }
                TextInput {
                    placeholder: "Password",
                    value: password,
                    password: true,
                }

                div { class: "flex space-x-2",
                    button {
                        class: "w-full bg-orange-400 text-white font-semibold
                                   py-3 px-4 transition duration-200 cursor-pointer",
                        // r#type: "submit",
                        onclick: move |e| {
                            e.prevent_default();
                            onlogin
                                .call(LoginRequest {
                                    username: username.to_string(),
                                    password: password.to_string(),
                                })
                        },
                        "Login"
                    }
                    button {
                        class: "w-full bg-orange-400 text-white font-semibold
                                   py-3 px-4 transition duration-200 cursor-pointer",
                        // r#type: "submit",
                        onclick: move |e| {
                            info!("sdfsdfdsf");
                            e.prevent_default();
                            onregister
                                .call(RegisterRequest {
                                    username: username.to_string(),
                                    password: password.to_string(),
                                })
                        },
                        "Register"
                    }
                }
            }
        }
    )
}

// #[component]
// pub fn LoginScreen() -> Element {
//     rsx! {
//         RainbowPanel {

//         }
//     }
// }

#[component]
pub fn AppWithSession(session: Signal<String>) -> Element {
    // use_effect(move || {
    //     set_client_header
    // });

    let mut app = use_store(AppState::new);
    let current_view = app.current_view();
    let socket =
        use_websocket(move || api::websocket(session.read().to_string(), WebSocketOptions::new()));

    let send = move |msg| {
        spawn(async move {
            if let Err(err) = socket.send(msg).await {
                error!("{}", err);
            }
        });
    };

    use_effect(move || {
        spawn(async move {
            info!("Requesting servers");
            _ = socket.send(ClientEvent::RequestMyServers).await;
        });
    });

    use_effect(move || {
        spawn(client_loop(app, socket));
    });

    use_effect(move || {
        if let Some(current_server) = app.current_server() {
            if current_server.channels().is_none() {
                spawn(async move {
                    _ = socket
                        .send(ClientEvent::RequestChannels {
                            server: *current_server.uuid().read(),
                        })
                        .await;
                });
            }
        }
    });

    use_effect(move || {
        if let Some(server) = app.current_server() {
            if let Some(channel) = server.current_channel() {
                if channel.messages().is_none() {
                    spawn(async move {
                        socket
                            .send(ClientEvent::RequestMessages {
                                server: *server.uuid().read(),
                                channel: *channel.uuid().read(),
                            })
                            .await;
                    });
                }
            }
        }
    });
    rsx! {

        div { class: "flex m-0 p-0 font-roboto",
            ServerList {
                view: app.current_view().read().clone(),
                servers: app.servers(),
                onselect: move |uuid| app.focus_server(uuid),
                onaddserver: move |_| {
                    app.current_view().set(View::CreateServer);
                },
            }

            match *current_view.read() {
                View::Loading => {
                    rsx! {
                        div { class: "min-h-screen w-full bg-linear-to-r from-red-400 to-green-500 flex flex-col items-center justify-center p-4" }
                    }
                }
                View::CreateServer => {
                    rsx! {
                        CreateServer {
                            onsubmit: move |server_name| send(ClientEvent::CreateServer {
                                server_name,
                            }),
                            onjoin: move |code| {
                                send(ClientEvent::JoinServer { invite_code: code });
                            }
                        }
                    }
                }
                View::Server(mut server) => {
                    let channel = server.current_channel();
                    rsx! {
                        ChannelListContainer {
                            channels: server.channels(),
                            selected_channel: channel.map(|s| { *s.uuid().read() }),
                            onselect: move |uuid| {
                                server.focus_channel(uuid);
                            },
                            onchanneladd: move |_| send(ClientEvent::CreateChannel {
                                server_id: *server.uuid().read(),
                            }),
                        }
                        if let Some(channel) = server.current_channel() {
                            // div { class: "flex flex-col w-full h-screen",
                            //     div {
                            //         class: "h-1/6 w-full bg-black border-b-4 border-orange-400 flex-none",
                            //     }
                            div { class: "w-full bg-linear-to-r from-red-400 to-green-500",
                                if let Some(messages) = *channel.messages().read() {
                                    MessageArea {
                                        channel_name: channel.name(),
                                        server_name: server.name(),
                                        messages,
                                        onsubmit: move |msg| send(ClientEvent::SendMessage {
                                            server: *server.uuid().read(),
                                            channel: *channel.uuid().read(),
                                            contents: msg,
                                        }),
                                        oninvite: move |_| {
                                            send(ClientEvent::CreateInvite { server_id: *server.uuid().read() })
                                        },
                                        invite_code: server.invite_code()
                                    }
                                }
                            }
                            // }
                        } else {
                            div { class: "min-h-screen w-full bg-linear-to-r from-red-400 to-green-500 flex flex-col items-center justify-center p-4" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn App() -> Element {
    info!("Rendering App");

    let mut session =
        use_synced_storage::<LocalStorage, String>("SESSION".to_string(), String::new);

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        match session.is_empty() {
            true => rsx! {
                Register {
                    onregister: move |r| {
                        info!("sdfsdfdsf 2");
                        spawn(async move {
                            info!("sdfsdfdsf 3");
                            match api::register(r).await {
                                Ok(res) => {
                                    match res {
                                        api::RegisterResponse::Ok => info!("Yay!"),
                                        api::RegisterResponse::UsernameTaken => info!("Username taken"),
                                    }
                                }
                                Err(err) => error!("{err}"),
                            };
                        });
                    },
                    onlogin: move |r| {
                        spawn(async move {
                            match api::login(r).await {
                                Ok(res) => {
                                    match res {
                                        api::LoginResponse::Ok { session: s } => {
                                            info!("got session {s}");
                                            session.set(s);
                                        }
                                        api::LoginResponse::Nah => info!("bad logins"),
                                    }
                                }
                                Err(err) => error!("Login error {err}"),
                            }
                        });
                    },
                }
            },
            false => rsx! {
                AppWithSession { session }
            },
        }
    }
}
