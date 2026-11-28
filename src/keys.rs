use blenderui::prelude::*;
use blenderui::vlist::Nav;

use crate::components::sidebar::{self, Sidebar};
use crate::components::thread::Chats;
use crate::search::Find;

#[derive(Clone, Copy)]
pub struct Keys {
    pub selected: Signal<usize>,
    pub shift: Signal<bool>,
    pub inbox: Signal<Chats>,
    pub find: Find,
    pub found: Signal<Option<Sidebar>>,
}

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

pub fn handle(e: &KeyDownEvent, w: &mut blenderui::Window, cx: &mut blenderui::App, keys: &Keys) {
    let m = e.keystroke.modifiers;
    keys.shift.set(m.shift);
    if w.text_field_focused() && Nav::from_key(&e.keystroke.key).is_some() {
        cx.stop_propagation();
    }
    let key = e.keystroke.key.to_ascii_lowercase();
    if let Some(command) = command(&key, m.control, m.shift, w.focused_id() == Some("find"), keys.find.open.get()) {
        cx.prevent_default();
        run(command, w, cx, keys);
    }
}

fn run(command: Command, w: &mut blenderui::Window, cx: &mut blenderui::App, keys: &Keys) {
    let Keys { selected, inbox, find, found, .. } = *keys;
    match command {
        Command::Cycle { back } => {
            w.focus_input("composer");
            let shown = found.get().or_else(|| inbox.with(|c| c.sidebar));
            if let Some(next) = shown.and_then(|rows| sidebar::neighbour(rows.read(cx), selected.get(), back)) {
                selected.set(next);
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
