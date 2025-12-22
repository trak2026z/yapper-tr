pub mod models;

use dioxus::logger::tracing::{info, Level};

use dioxus::prelude::*;

use uuid::Uuid;

use crate::models::*;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/styling/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::logger::init(Level::INFO).expect("logger failed to init");
    // #[cfg(feature = "server")]
    // dioxus::serve(|| async move {
    //     use std::sync::Arc;

    //     use crate::server::ServerState;

    //     let router = dioxus::server::router(App).with_state(Arc::<ServerState>::default());
    //     Ok(router)
    // });

    // #[cfg(not(feature = "server"))]
    dioxus::launch(App);
}

#[store]
impl<Lens> Store<Server, Lens> {
    fn current_channel(&self) -> Store<Channel> {
        for channel in self.channels().read().iter() {
            if *channel.uuid().read() == *self.selected_channel_uuid().read() {
                return channel.clone();
            }
        }

        unreachable!();
    }

    fn focus_channel(&mut self, uuid: Uuid) {
        self.selected_channel_uuid().set(uuid);
    }
}

#[store]
impl<Lens> Store<AppState, Lens> {
    fn current_server(&self) -> Option<Store<Server>> {
        for server in self.servers().read().iter() {
            if Some(*server.uuid().read()) == *self.current_server_uuid().read() {
                return Some(Store::clone(server));
            }
        }
        return None;
    }

    fn focus_server(&mut self, uuid: Uuid) {
        self.current_server_uuid().set(Some(uuid));
    }

    fn send_message(&mut self, msg: String) {
        let server = self.current_server();
        if let Some(server) = server {
            let channel = server.current_channel();
            channel.messages().write().push(Message {
                author: "Hodenverstummelung".to_string(),
                contents: msg,
            });
        }
    }
}

#[component]
fn ServerList(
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
fn ServerButton(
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
fn ChannelList(
    channels: ReadSignal<Vec<Store<Channel>>>,
    selected_channel: ReadSignal<Uuid>,
    onselect: EventHandler<Uuid>,
) -> Element {
    rsx! {
        div { class: "flex flex-none flex-col h-screen w-40 bg-black border-4 border-x-orange-400 space-y-2 p-2",
            for channel in channels.iter() {
                ChannelButton {
                    name: channel.name(),
                    is_selected: *channel.uuid().read() == *selected_channel.read(),
                    onclick: {
                        let uuid = *channel.uuid().read();
                        move |_| onselect.call(uuid)
                    },
                }
            }
        }
    }
}

#[component]
fn ChannelButton(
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
fn MessageArea(app: Store<AppState>, messages: ReadSignal<Vec<Message>>) -> Element {
    rsx! {
        div { class: "flex flex-col-reverse h-screen grow bg-linear-to-r from-red-400 to-green-500",
            MessageBox { app }
            Messages { messages }
        }
    }
}

#[component]
fn MessageBox(app: Store<AppState>) -> Element {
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
                        app.send_message(contents.take());
                    }
                },
            }
            div {
                class: "bg-black bordered border-red-500 text-red-500 rounded-none font-lora font-extrabold uppercase w-20 flex items-center cursor-pointer justify-center transition duration-100 hover:animate-[blink_.1s_steps(1)_infinite]",
                onclick: move |_| {
                    app.send_message(contents.take());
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
fn Messages(messages: ReadSignal<Vec<Message>>) -> Element {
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
fn App() -> Element {
    let mut app = use_store(AppState::new);
    let current_server = app.current_server();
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
                ChannelList {
                    channels: server.channels(),
                    selected_channel: server.current_channel().uuid(),
                    onselect: move |uuid| {
                        server.focus_channel(uuid);
                    },
                }
                MessageArea { app, messages: server.current_channel().messages() }
            }
        }
    }
}

#[get("/api/hello-world")]
async fn hello_world() -> Result<String> {
    Ok("Hello world!".to_string())
}
