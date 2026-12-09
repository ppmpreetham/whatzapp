use blenderui::prelude::*;
use blenderui::vlist::variable_list;

use super::context::show;
use super::list::{chat, hover};
use crate::hub::Hub;

#[component]
pub fn Feed(hub: Hub) {
    rsx! {
        <div id="chatlist" class="flex-1 min-h-0" onClick={move |_, w, _| w.focus_input("composer")}
             onContextMenu={move |e, w, cx| show(hub, (e.position.x.0, e.position.y.0), w, cx)}>
            {hub.shown().map(|rows| rsx! { {variable_list(&rows).on_item_click(move |i, list| chat(list, i).into_iter().for_each(|at| hub.open(at))).on_item_hover(move |item, list| if hover(list, item) { hub.pulse() }).size_full()} })}
        </div>
    }
}
