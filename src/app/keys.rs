use blenderui::prelude::*;
use blenderui::vlist::Nav;

use crate::backend::paste;
use crate::components::sidebar::{self, Tab};
use crate::hub::Hub;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    Cycle { back: bool },
    OpenFind,
    OpenSearch,
    CloseFind,
    Step { back: bool },
}

fn command(key: &str, control: bool, shift: bool, in_find: bool, find_open: bool) -> Option<Command> {
    match (control, key) {
        (true, tab) if tab.ends_with("tab") => Some(Command::Cycle { back: shift }),
        (true, "f") if !shift => Some(Command::OpenFind),
        (true, "f" | "k") => Some(Command::OpenSearch),
        (false, "escape") if find_open => Some(Command::CloseFind),
        (false, "enter" | "return") if in_find => Some(Command::Step { back: shift }),
        _ => None,
    }
}

pub fn handle(e: &KeyDownEvent, w: &mut blenderui::Window, cx: &mut blenderui::App, hub: &Hub) {
    let m = e.keystroke.modifiers;
    hub.shift.set(m.shift);
    let key = e.keystroke.key.to_ascii_lowercase();
    if w.focused_id() == Some("composer") && matches!(key.as_str(), "up" | "arrowup" | "down" | "arrowdown") && hub.shortcode.step(key.ends_with("up")) {
        cx.prevent_default();
        cx.stop_propagation();
        return;
    }
    if w.text_field_focused() && Nav::from_key(&e.keystroke.key).is_some() {
        cx.stop_propagation();
    }
    if w.focused_id() == Some("search") && matches!(key.as_str(), "escape" | "enter" | "return") {
        w.focus_input("composer");
        cx.prevent_default();
        return;
    }
    if m.control && key == "v" {
        paste::grab();
    }
    if key == "escape" && (hub.settings.get() || hub.view.get().is_some() || !hub.upload.get().is_empty() || hub.reply.with(Option::is_some) || hub.forward.with(Option::is_some) || hub.poll.get() || hub.roster.open.get() || hub.tags.get() || sidebar::opened(hub.menu) || hub.code.with(Option::is_some)) {
        hub.reply.set(None);
        hub.forward.set(None);
        hub.poll.set(false);
        hub.code.set(None);
        hub.tags.set(false);
        sidebar::shut(hub.menu);
        hub.roster.open.set(false);
        hub.view.set(None);
        hub.upload.set(Vec::new());
        hub.settings.set(false);
        w.repaint();
        cx.prevent_default();
        return;
    }
    if let Some(command) = command(&key, m.control, m.shift, w.focused_id() == Some("find"), hub.find.open.get()) {
        cx.prevent_default();
        run(command, w, cx, hub);
    } else if key == "escape" && matches!(hub.tab.get(), Tab::Archived | Tab::Locked) {
        cx.prevent_default();
        hub.pick(Tab::All, cx);
    }
}

fn run(command: Command, w: &mut blenderui::Window, cx: &mut blenderui::App, hub: &Hub) {
    let Hub { selected, inbox, find, .. } = *hub;
    match command {
        Command::Cycle { back } => {
            w.focus_input("composer");
            if let Some(next) = hub.shown().and_then(|rows| sidebar::neighbour(rows.read(cx), selected.get(), back)) {
                hub.open(next);
            }
        }
        Command::OpenFind => {
            find.open.set(true);
            w.focus_input("find");
        }
        Command::OpenSearch => w.focus_input("search"),
        Command::CloseFind => {
            find.open.set(false);
            w.focus_input("composer");
        }
        Command::Step { back } => find.step(inbox, selected.get(), back, cx),
    }
}
