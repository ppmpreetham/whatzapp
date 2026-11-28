use blenderui::prelude::*;

use super::bar::Bar;
use super::feed::Feed;
use super::field::Field;
use super::syncing::Syncing;
use crate::hub::Hub;
use crate::{theme, utils};

#[component]
pub fn Panel(hub: Hub) {
    rsx! {
        <div class="w-96 shrink-0 flex flex-col overflow-hidden border-r" style={utils::style(&[("border-color", "border")])}>
            <div class="flex items-center justify-between px-4 py-3">
                <span class="text-lg font-semibold">"Chats"</span>
                <div class={format!("size-8 rounded-full flex items-center justify-center cursor-pointer hover:bg-[{}]", theme::color("secondary.active.background"))}>
                    <img src="public/icons/search.svg" width="16" height="16" />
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
