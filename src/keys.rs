use blenderui::prelude::*;
use blenderui::vlist::Nav;

pub fn handle(e: &KeyDownEvent, w: &mut blenderui::Window, cx: &mut blenderui::App, count: usize, selected: Signal<usize>, shift: Signal<bool>) {
    let m = e.keystroke.modifiers;
    shift.set(m.shift);
    if w.text_field_focused() && Nav::from_key(&e.keystroke.key).is_some() {
        cx.stop_propagation();
    }
    if m.control && e.keystroke.key.to_ascii_lowercase().ends_with("tab") {
        cx.prevent_default();
        w.focus_input("composer");
        if count > 0 {
            selected.set((selected.get() + if m.shift { count - 1 } else { 1 }) % count);
        }
    }
}
