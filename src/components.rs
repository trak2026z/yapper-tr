use crate::api::ClientEvent;
use crate::client::client_loop;
use crate::models::AppStateStoreImplExt;
use crate::{api, models::*};
use dioxus::fullstack::{WebSocketOptions, use_websocket};
use dioxus::prelude::*;
use uuid::Uuid;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/styling/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[component]
pub fn ServerList(
    servers: ReadSignal<Vec<Store<Server>>>,
    selected_server: ReadSignal<Option<Uuid>>,
    onselect: EventHandler<Uuid>,
) -> Element {
    rsx! {
        div { class: "flex-row flex-none h-screen w-20 bg-black space-y-2 p-2",
            for server in servers.iter() {
                ServerButton {
                    name: server.name(),
                    is_selected: Some(*server.uuid().read()) == *selected_server.read(),
                    onclick: {
                        let uuid = *server.uuid().read();
                        move |_| { onselect.call(uuid) }
                    },
                }
            }
        }
    }
}

#[component]
pub fn ServerButton(
    name: ReadSignal<String>,
    is_selected: ReadSignal<bool>,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        div {
            class: format!(
                "flex w-16 h-16 items-center text-orange-400 border-2 border-orange-400 justify-center cursor-pointer {}",
                if *is_selected.read() { "bg-black" } else { "bg-black" },
            ),
            onclick,
            {name}
        }
    }
}

#[component]
pub fn ChannelList(
    channels: ReadSignal<Vec<Store<Channel>>>,
    selected_channel: ReadSignal<Option<Uuid>>,
    onselect: EventHandler<Uuid>,
) -> Element {
    rsx! {
        for channel in channels.iter() {
            ChannelButton {
                name: channel.name(),
                is_selected: Some(*channel.uuid().read()) == *selected_channel.read(),
                onclick: {
                    let uuid = *channel.uuid().read();
                    move |_| onselect.call(uuid)
                },
            }
        }
    }
}

#[component]
pub fn ChannelListContainer(
    channels: ReadSignal<Option<Vec<Store<Channel>>>>,
    selected_channel: ReadSignal<Option<Uuid>>,
    onselect: EventHandler<Uuid>,
) -> Element {
    rsx! {
        div { class: "flex flex-none flex-col h-screen w-40 bg-black border-4 border-x-orange-400 space-y-2 p-2",
            if let Some(channels) = channels.read().clone() {
                ChannelList { channels, selected_channel, onselect }
            }
        }
    }
}

#[component]
pub fn ChannelButton(
    name: ReadSignal<String>,
    is_selected: ReadSignal<bool>,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        div {
            class: format!(
                "flex w-36 h-8 font-roboto font-bold items-center justify-end align-right cursor-pointer border-4 border-y-red-500 border-x-black rounded-none py-4 text-orange-400 {}",
                if *is_selected.read() { "bg-black" } else { "bg-black" },
            ),
            onclick,
            {name}
        }
    }
}

#[component]
pub fn MessageArea(onsubmit: EventHandler<String>, messages: ReadSignal<Vec<Message>>) -> Element {
    rsx! {
        div { class: "flex flex-col-reverse h-screen grow bg-linear-to-r from-red-400 to-green-500",
            MessageBox { onsubmit }
            Messages { messages }
        }
    }
}

#[component]
pub fn MessageBox(onsubmit: EventHandler<String>) -> Element {
    let mut contents = use_signal(String::new);
    rsx! {
        div { class: "flex flex-row bg-black p-2 space-x-2 border-t-4 border-orange-400",
            textarea {
                class: "flex-auto h-20 resize-none font-roboto-condensed font-bold text-white bg-black bordered border-yellow-400 text-yellow-400 giga-shadow outline-none p-2",

                placeholder: "Napisz coś...",
                value: "{contents}",
                oninput: move |e| contents.set(e.value().clone()),
                onkeydown: move |event| {
                    if event.data.key() == Key::Enter {
                        event.prevent_default();
                        onsubmit.call(contents.take());
                        // app.send_message(contents.take());
                    }
                },
            }
            div {
                class: "bg-black bordered border-red-500 text-red-500 rounded-none font-lora font-extrabold uppercase w-20 flex items-center cursor-pointer justify-center transition duration-100 hover:animate-[blink_.1s_steps(1)_infinite]",
                onclick: move |_| {
                    onsubmit.call(contents.take());
                },
                div { class: "text-center",
                    div { {"送信"} }
                    div { {"Send"} }
                }
            }
        }
    }
}

#[component]
pub fn Messages(messages: ReadSignal<Vec<Message>>) -> Element {
    rsx! {
        div { class: "overflow-auto p-2 flex flex-col space-y-2",
            for message in messages.read().iter() {
                div { class: "flex flex-col text-orange-400 p-2",
                    div { class: "bg-black border-4 flex flex-row border-orange-400 border-b-black w-fit p-2 pb-1 z-50 shadow-[0_3px_0_#000]",
                        div { class: "w-fit font-roboto-condensed font-bold uppercase text-yellow-400 giga-shadow p-1 bordered",
                            span { {message.author.clone()} }
                        }
                        div { class: "striped w-20 ml-2 p-2 hover:animate-[blink_.1s_steps(1)_infinite]" }
                    }
                    div { class: "w-full font-bold border-orange-400 bg-black border-4 p-2 z-0",
                        span { {message.contents.clone()} }
                    }
                }
            }
        }
    }
}

#[component]
pub fn App() -> Element {
    info!("Rendering App");
    let mut app = use_store(AppState::new);
    let current_server = app.current_server();

    let socket = use_websocket(move || api::websocket(WebSocketOptions::new()));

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

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        div { class: "flex m-0 p-0 font-roboto",
            ServerList {
                servers: app.servers(),
                selected_server: app.current_server_uuid(),
                onselect: move |uuid| app.focus_server(uuid),
            }
            if let Some(mut server) = current_server {
                {
                    let channel = server.current_channel();
                    rsx! {
                        ChannelListContainer {
                            channels: server.channels(),
                            selected_channel: channel.map(|s|{*s.uuid().read()}),
                            onselect: move |uuid| {
                                server.focus_channel(uuid);
                            },
                        }
                        if let Some(channel) = server.current_channel() {
                            MessageArea {
                                messages: channel.messages(),
                                onsubmit: move |msg| {
                                    spawn(async move {
                                        _ = socket
                                            .send(ClientEvent::SendMessage {
                                                server: *server.uuid().read(),
                                                channel: *channel.uuid().read(),
                                                contents: msg,
                                            })
                                            .await;
                                    });
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
