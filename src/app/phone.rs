use blenderui::prelude::*;
use blenderui::{point, px, size, Bounds};

use crate::backend::call::{Act, Call};
use crate::backend::event;
use crate::components::call::Ring;
use crate::hub::{Hub, Screen};

struct Phone {
    hub: Hub,
    seed: Option<Call>,
}

impl Render for Phone {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let hub = self.hub;
        let screen = use_signal(Screen { call: self.seed.take(), ..Screen::default() });
        hub.screen.update_untracked(|s| *s = Some(screen));
        let Screen { call, peer, own } = screen.get();
        rsx! {
            <html class="size-full">
                {match call {
                    Some(call) => rsx! { <Ring hub={hub} call={call} peer_image={peer} own_image={own} /> },
                    None => rsx! { <div /> },
                }}
            </html>
        }
    }
}

pub fn watch(cx: &mut blenderui::App, hub: Hub) {
    cx.on_window_closed(move |id, _| {
        if hub.ring.get() == Some(id) {
            hub.ring.set(None);
            hub.screen.update_untracked(|s| *s = None);
            event::call(Act::Hangup);
        }
    });
}

pub fn sync(hub: Hub, cx: &mut blenderui::App, call: Option<&Call>) {
    match (call, hub.ring.get()) {
        (Some(call), None) => {
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(0.0), px(0.0)), size: size(px(360.0), px(480.0)) })),
                titlebar: Some(TitlebarOptions { title: Some(hub.name(&call.peer).into()) }),
                ..WindowOptions::default()
            };
            if let Ok(window) = cx.open_window(options, |_, cx| cx.new(|_| Phone { hub, seed: Some(call.clone()) })) {
                hub.ring.set(Some(window.id));
            }
        }
        (None, Some(id)) => {
            hub.ring.set(None);
            hub.screen.update_untracked(|s| *s = None);
            cx.close_window(id);
        }
        _ => {}
    }
}
