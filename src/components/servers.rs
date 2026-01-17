use crate::components::{RainbowPanel, TextInput};
use crate::models::*;
use dioxus::prelude::*;
use uuid::Uuid;

#[component]
pub fn ServerList(
    servers: ReadSignal<Vec<Store<Server>>>,
    view: ReadSignal<View>,
    onselect: EventHandler<Uuid>,
    onaddserver: EventHandler<()>,
    onlogout: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "flex-row flex-none h-screen w-20 bg-black space-y-2 p-2 overflow-scroll",
            for server in servers.iter() {
                ServerButton {
                    name: server.name(),
                    is_selected: if let View::Server(s) = *view.read() { *s.uuid().read() == *server.uuid().read() } else { false },
                    onclick: {
                        let uuid = *server.uuid().read();
                        move |_| { onselect.call(uuid) }
                    },
                }
            }
            ServerButton {
                name: "+",
                is_selected: matches!(*view.read(), View::CreateServer),
                onclick: move |_| onaddserver.call(()),
            }
            ServerButton {
                name: "Logout",
                is_selected: false,
                onclick: move |_| onlogout.call(()),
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
                "flex w-16 h-16 items-center  border-2 border-orange-400 justify-center cursor-pointer overflow-hidden {}",
                if *is_selected.read() {
                    "text-black bg-orange-400"
                } else {
                    "bg-black text-orange-400"
                },
            ),
            onclick,
            {name}
        }
    }
}

#[component]
pub fn CreateServer(onsubmit: EventHandler<String>, onjoin: EventHandler<String>) -> Element {
    let server_name = use_signal(String::new);
    let invite_code = use_signal(String::new);
    rsx!(
        RainbowPanel {
            h1 { class: "text-3xl font-bold text-orange-400 mb-8", "Stwórz lub dołącz do serwera" }
            div { class: "flex space-x-4",
                form {
                    class: "space-y-6",
                    onsubmit: move |e| {
                        e.prevent_default();
                        onsubmit.call(server_name.read().clone())
                    },

                    TextInput {
                        placeholder: "Nazwa serwera",
                        value: server_name,
                        password: false,
                    }

                    button {
                        class: "w-full bg-orange-400 text-white font-semibold
                                   py-3 px-4 transition duration-200",
                        r#type: "submit",
                        "Stwórz"
                    }
                }

                form {
                    class: "space-y-6",
                    onsubmit: move |e| {
                        e.prevent_default();
                        onjoin.call(invite_code.read().clone())
                    },

                    TextInput {
                        placeholder: "Kod zaproszenia",
                        value: invite_code,
                        password: false,
                    }

                    button {
                        class: "w-full bg-orange-400 text-white font-semibold
                                   py-3 px-4 transition duration-200",
                        r#type: "submit",
                        "Dołącz"
                    }
                }
            }
        }
    )
}
