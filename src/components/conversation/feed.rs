use blenderui::motion::use_motion_value;
use blenderui::prelude::*;
use blenderui::vars;
use blenderui::vlist::variable_list;

use crate::backend::event;
use crate::components::thread::{anchor, copy, download, hover, select, visit, zoom, LINK, Anchor, Chats, Dock};

#[component]
pub fn Feed(inbox: Signal<Chats>, chat: usize, view: Signal<Option<String>>) {
    let (thread, jid) = inbox.with(|c| c.list.get(chat).map(|c| (c.thread, c.jid.clone())).unzip());
    let open = use_signal(None::<Anchor>);
    let pointing = use_signal(false);
    let hitting = jid.clone();
    let beat = use_motion_value(0.0);
    let _ = beat.get();
    use_effect!(move || open.set(None), [chat]);

    rsx! {
        <div class={if pointing.get() { "relative flex-1 min-h-0 cursor-pointer" } else { "relative flex-1 min-h-0" }}>
            {match thread {
                Some(thread) => rsx! { {variable_list(&thread)
                    .on_item_click(select)
                    .on_item_hit(move |i, part, list| if let Some(jid) = &hitting {
                        match part {
                            1 => {
                                download(i, list, jid);
                                beat.animate(beat.get() + 1.0, vars! { duration: 6.0, ease: "none" });
                            }
                            2 => open.set(anchor(i, list, jid)),
                            3 => zoom(i, list, view),
                            n if n >= LINK => visit(i, n - LINK, list),
                            _ => {}
                        }
                    })
                    .on_item_hover(move |i, list| if open.get().is_none() { hover(i, list) })
                    .on_part_hover(move |part| if pointing.get() != (part != 0) { pointing.set(part != 0) })
                    .on_copy(copy)
                    .on_view_change(move |info| if let (0, Some(jid)) = (info.range.start, &jid) { event::older(jid, info.count) })
                    .size_full()} },
                None => rsx! { <div /> },
            }}
            {match open.get() {
                Some(_) => rsx! { <Dock open={open} /> },
                None => rsx! { <div /> },
            }}
        </div>
    }
}
