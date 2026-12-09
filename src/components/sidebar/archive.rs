use blenderui::prelude::*;

use super::tabs::{tucked, Tab};
use crate::hub::Hub;
use crate::utils;

#[component]
pub fn Archive(hub: Hub, tab: Tab, back: bool) {
    let (_, unread) = hub.inbox.with(|c| tucked(c, tab));
    let (icon, label) = if back { ("left", "Back to chats") } else { ("archive", "Archived") };

    rsx! {
        <div class="mx-2 mb-1 h-12 px-3 flex items-center gap-4 rounded-lg cursor-pointer transition-[background-color] duration-150 hover:bg-[color:var(--wz-chip)]" onClick={move |_, _, cx| match (back, tab) {
            (true, _) => hub.pick(Tab::All, cx),
            _ => hub.pick(tab, cx),
        }}>
            <img src={format!("public/icons/{icon}.svg")} width="20" height="20" />
            <span class="flex-1 text-sm">{label}</span>
            {(!back && unread > 0).then(|| rsx! { <span class="text-xs" style={utils::style(&[("color", "primary.background")])}>{unread.to_string()}</span> })}
        </div>
    }
}
