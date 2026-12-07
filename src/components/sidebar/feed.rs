use blenderui::prelude::*;
use blenderui::vlist::variable_list;

use super::list::{chat, hover};
use crate::hub::Hub;

#[component]
pub fn Feed(hub: Hub) {
    rsx! {
        <div class="flex-1 min-h-0" onClick={move |_, w, _| w.focus_input("composer")}>
            {match hub.shown() {
                Some(rows) => rsx! { {variable_list(&rows).on_item_click(move |i, list| chat(list, i).into_iter().for_each(|at| hub.selected.set(at))).on_item_hover(move |item, list| if hover(list, item) { hub.pulse() }).size_full()} },
                None => rsx! { <div /> },
            }}
        </div>
    }
}
