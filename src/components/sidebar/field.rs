use blenderui::prelude::*;

use crate::hub::Hub;
use crate::utils;

#[component]
pub fn Field(hub: Hub) {
    rsx! {
        <label class="ml-2 mr-[18px] mb-2 px-3 h-9 flex items-center gap-2 rounded-full" style={utils::style(&[("background-color", "secondary.background")])}>
            <img src="public/icons/search.svg" width="16" height="16" />
            <textarea id="search" class="flex-1 min-w-0 bg-transparent border-none outline-none resize-none text-sm leading-5" style={utils::style(&[("color", "foreground")])} rows="1" live="true" placeholder="Search" value={hub.query.get()} onInput={move |e, _, cx| hub.ask(&e.value.replace(['\n', '\t'], ""), cx)} />
        </label>
    }
}
