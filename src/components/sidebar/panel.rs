use blenderui::prelude::*;

use super::bar::Bar;
use super::feed::Feed;
use super::field::Field;
use super::syncing::Syncing;
use crate::hub::Hub;
use crate::storage::avatars;
use crate::utils;

#[component]
pub fn Panel(hub: Hub) {
    rsx! {
        <div class="w-96 shrink-0 flex flex-col overflow-hidden border-r" style={utils::style(&[("border-color", "border")])}>
            <div class="flex items-center justify-between px-4 py-3">
                <span class="text-lg font-semibold">"Chats"</span>
                <div class="shrink-0 size-9 rounded-[18px] overflow-hidden cursor-pointer" onClick={move |_, _, _| hub.settings.set(true)} style={utils::style(&[("background-color", "secondary.background")])}>
                    {if hub.me.get().is_empty() { rsx! { <div /> } } else { rsx! { <img src={avatars::round(&hub.me.get())} class="size-full" /> } }}
                </div>
            </div>
            {match hub.sync.get() {
                Some(percent) => rsx! { <Syncing percent={percent} /> },
                None => rsx! { <div /> },
            }}
            <Field hub={hub} />
            <Bar hub={hub} />
            <Feed hub={hub} />
        </div>
    }
}
