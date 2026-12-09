use blenderui::prelude::*;

use super::bar::Bar;
use super::feed::Feed;
use super::field::Field;
use super::syncing::Syncing;
use crate::hub::Hub;
use crate::storage::avatars;
use crate::utils;
use crate::theme;

#[component]
pub fn Panel(hub: Hub) {
    rsx! {
        <div id="sidebar" class="w-96 shrink-0 flex flex-col overflow-hidden border-r" style={format!("{};{}", utils::style(&[("border-color", "border")]), theme::vars())}>
            <div class="flex items-center justify-between px-4 py-3">
                <span class="text-lg font-semibold">"Chats"</span>
                <div class="shrink-0 size-9 rounded-[18px] overflow-hidden cursor-pointer" onClick={move |_, _, _| hub.settings.set(true)} style={utils::style(&[("background-color", "secondary.background")])}>
                    {(!(hub.me.get().is_empty())).then(|| rsx! { <img src={avatars::round(&hub.me.get())} class="size-full" /> })}
                </div>
            </div>
            {hub.sync.get().map(|percent| rsx! { <Syncing percent={percent} /> })}
            <Field hub={hub} />
            <Bar hub={hub} />
            <Feed hub={hub} />
        </div>
    }
}
