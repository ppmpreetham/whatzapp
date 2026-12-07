use blenderui::UiSender;

use crate::backend::event;
use crate::components::sidebar;
use crate::hub::Hub;

pub fn selection(ui: &UiSender, hub: Hub) {
    let at = hub.selected.get();
    hub.find.clear();
    if let Some(jid) = hub.inbox.update_untracked(|c| c.list.get(at).map(|c| c.jid.clone())) {
        event::read(&jid);
        event::members(&jid);
    }
    ui.send(move |cx| {
        if let Some(rows) = hub.shown() {
            rows.update(cx, |state, cx| {
                sidebar::reveal(state, at);
                cx.notify();
            });
        }
    });
}
