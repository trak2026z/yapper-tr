use crate::models::*;
use dioxus::prelude::*;

#[component]
pub fn Messages(messages: ReadSignal<Vec<Message>>) -> Element {
    rsx! {
        div { class: "flex-auto overflow-auto p-2 flex flex-col-reverse space-y-2",
            for message in messages.read().iter().rev() {
                div { class: "flex flex-col text-orange-400 p-2",
                    div { class: "bg-black border-4 flex flex-row border-orange-400 border-b-black w-fit p-2 pb-1 z-50 shadow-[0_3px_0_#000]",
                        div { class: "w-fit font-roboto-condensed font-bold uppercase text-yellow-400 giga-shadow p-1 bordered",
                            span { {message.author.clone()} }
                        }
                        div { class: "striped w-20 ml-2 p-2 hover:animate-[blink_.1s_steps(1)_infinite]" }
                    }
                    div { class: "w-full font-bold border-orange-400 bg-black border-4 p-2 z-0 overflow-hidden",
                        span { {message.contents.clone()} }
                    }
                }
            }
        }
    }
}

#[component]
pub fn MessageArea(
    server_name: ReadSignal<String>,
    onsubmit: EventHandler<String>,
    messages: ReadSignal<Vec<Message>>,
    channel_name: ReadSignal<String>,
    invite_code: ReadSignal<Option<String>>,
    oninvite: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "h-screen flex flex-col-reverse grow bg-linear-to-r from-red-400 to-green-500",
            MessageBox { onsubmit }
            Messages { messages }
            Header {
                server_name,
                channel_name,
                invite_code,
                oninvite,
            }
        }
    }
}

#[component]
pub fn Header(
    server_name: ReadSignal<String>,
    channel_name: ReadSignal<String>,
    invite_code: ReadSignal<Option<String>>,
    oninvite: EventHandler<()>,
) -> Element {
    rsx! {

        div { class: "flex flex-row bg-black p-1 space-x-2 border-b-4 border-orange-400 flex-none",
            span { class: "flex-auto text-orange-400",
                {format!("{} // {}", server_name, channel_name)}
            }
            match &*invite_code.read() {

                Some(code) => {
                    rsx! {
                        div { class: "flex-none border-2 border-orange-400 text-orange-400 cursor-pointer p-1",
                            {code.to_string()}
                        }
                    }

                }
                None => {
                    rsx! {
                        button {
                            class: "p-1 flex-none border-2 border-orange-400 text-orange-400 cursor-pointer",
                            onclick: move |_| oninvite.call(()),
                            {"Zaproś"}
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn MessageBox(onsubmit: EventHandler<String>) -> Element {
    let mut contents = use_signal(String::new);
    rsx! {
        div { class: "flex flex-row bg-black p-2 space-x-2 border-t-4 border-orange-400 flex-none",
            textarea {
                class: "flex-auto h-20 resize-none font-roboto-condensed font-bold text-white bg-black bordered border-yellow-400 text-yellow-400 giga-shadow outline-none p-2",

                placeholder: "Napisz coś...",
                value: "{contents}",
                oninput: move |e| contents.set(e.value()),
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
