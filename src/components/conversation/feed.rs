use blenderui::prelude::*;
use blenderui::vlist::variable_list;

use crate::backend::event;
use crate::components::thread::{copy, select, Chats};

#[component]
pub fn Feed(inbox: Signal<Chats>, chat: usize) {
    let (thread, jid) = inbox.with(|c| c.list.get(chat).map(|c| (c.thread, c.jid.clone())).unzip());

    rsx! {
        <div class="flex-1 min-h-0">
            {match thread {
                Some(thread) => rsx! { {variable_list(&thread).on_item_click(select).on_copy(copy).on_view_change(move |info| if let (0, Some(jid)) = (info.range.start, &jid) { event::older(jid, info.count) }).size_full()} },
                None => rsx! { <div /> },
            }}
        </div>
    }
}
