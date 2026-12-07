use std::sync::atomic::{AtomicBool, Ordering};

use blenderui::shell::{self, MenuItem, ShellEvent, Tray};

use crate::hub::Hub;

const QUIT: u32 = 1;
const NAME: &str = "whatzapp";

static ACTIVE: AtomicBool = AtomicBool::new(true);

pub fn start(cx: &mut blenderui::App, hub: Hub) {
    shell::set_app_id(NAME);
    hub.tray.set(Tray::new(None, NAME).inspect(|tray| {
        tray.set_menu(&[MenuItem::action(QUIT, "Quit")]);
    }));
    cx.on_shell_event(|event, cx| {
        if matches!(event, ShellEvent::MenuItem { id: QUIT, .. }) {
            cx.quit();
        }
    });
    cx.on_window_activation(|_, active, _| ACTIVE.store(active, Ordering::Relaxed));
}

pub fn alert(title: &str, body: &str) {
    if !ACTIVE.load(Ordering::Relaxed) {
        shell::notify(title, body, None);
    }
}
