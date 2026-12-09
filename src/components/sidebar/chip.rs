use blenderui::prelude::*;

use super::tabs::{self, Tab};
use crate::hub::Hub;
use crate::utils;

#[component]
pub fn Chip(hub: Hub, tab: Tab) {
    let on = hub.tab.get() == tab;
    let text = match tab {
        Tab::Tag(at) => hub.inbox.with(|c| c.labels.get(at).map(|(_, name)| name.clone()).unwrap_or_default()),
        _ => tab.to_string(),
    };
    let count = if tab == Tab::Unread { hub.inbox.with(tabs::unread) } else { 0 };
    let (edge, ink, fill) = if on { ("primary.background", "primary.background", "secondary.background") } else { ("border", "muted.foreground", "background") };

    rsx! {
        <div class="shrink-0 h-8 px-3 rounded-[16px] border flex items-center justify-center text-sm cursor-pointer" style={utils::style(&[("border-color", edge), ("color", ink), ("background-color", fill)])} onClick={move |_, _, cx| hub.pick(tab, cx)}>
            {text}
            {if count > 0 { rsx! { <span class="ml-1.5 text-xs" style={utils::style(&[("color", "foreground")])}>{count.to_string()}</span> } } else { rsx! { <span /> } }}
        </div>
    }
}
