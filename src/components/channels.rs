use crate::models::*;
use dioxus::prelude::*;
use uuid::Uuid;

#[component]
pub fn ChannelList(
    channels: ReadSignal<Vec<Store<Channel>>>,
    selected_channel: ReadSignal<Option<Uuid>>,
    onselect: EventHandler<Uuid>,
    onchanneladd: EventHandler<()>,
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

        ChannelButton {
            name: "+",
            is_selected: selected_channel.read().is_none(),
            onclick: move |_| onchanneladd.call(()),
        }
    }
}

#[component]
pub fn ChannelListContainer(
    channels: ReadSignal<Option<Vec<Store<Channel>>>>,
    selected_channel: ReadSignal<Option<Uuid>>,
    onselect: EventHandler<Uuid>,
    onchanneladd: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "flex flex-none flex-col h-screen w-40 bg-black border-4 border-x-orange-400 space-y-2 p-0 overflow-scroll",
            if let Some(channels) = channels.read().clone() {
                ChannelList {
                    channels,
                    selected_channel,
                    onselect,
                    onchanneladd,
                }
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
                "flex w-36 h-8 font-roboto font-bold items-center justify-end align-right cursor-pointer border-4 border-y-red-500 border-x-black rounded-none py-4 {}",
                if *is_selected.read() {
                    "bg-red-500 text-black"
                } else {
                    "bg-black text-orange-400"
                },
            ),
            onclick,
            {name}
        }
    }
}
