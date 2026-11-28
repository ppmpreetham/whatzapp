use blenderui::prelude::*;

use super::tabs::{self, Tab};
use crate::hub::Hub;
use crate::utils;

#[component]
pub fn Archive(hub: Hub, back: bool) {
    let (_, unread) = hub.inbox.with(tabs::archived);

    rsx! {
        <div class="mx-2 mb-1 h-12 px-3 flex items-center gap-4 rounded-lg cursor-pointer" onClick={move |_, _, cx| hub.pick(if back { Tab::All } else { Tab::Archived }, cx)}>
            <img src={if back { "public/icons/left.svg" } else { "public/icons/archive.svg" }} width="20" height="20" />
            <span class="flex-1 text-sm">{if back { "Back to chats" } else { "Archived" }}</span>
            {if !back && unread > 0 { rsx! { <span class="text-xs" style={utils::style(&[("color", "primary.background")])}>{unread.to_string()}</span> } } else { rsx! { <span /> } }}
        </div>
    }
}
