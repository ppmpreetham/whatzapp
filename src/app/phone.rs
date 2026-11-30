use blenderui::prelude::*;
use blenderui::{point, px, size, Bounds};

use crate::backend::call::{Act, Call};
use crate::backend::event;
use crate::components::call::Ring;
use crate::hub::Hub;

struct Phone {
    hub: Hub,
}

impl Render for Phone {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let hub = self.hub;
        rsx! {
            <html class="size-full">
                {match hub.call.get() {
                    Some(call) => rsx! { <Ring hub={hub} call={call} /> },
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
            event::call(Act::Hangup);
        }
    });
}

pub fn sync(hub: Hub, cx: &mut blenderui::App, call: Option<&Call>) {
    match (call, hub.ring.get()) {
        (Some(_), None) => {
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(0.0), px(0.0)), size: size(px(360.0), px(480.0)) })),
                titlebar: Some(TitlebarOptions { title: Some("Call".into()) }),
                is_resizable: Some(false),
                ..WindowOptions::default()
            };
            if let Ok(window) = cx.open_window(options, |_, cx| cx.new(|_| Phone { hub })) {
                hub.ring.set(Some(window.id));
            }
        }
        (None, Some(id)) => {
            hub.ring.set(None);
            cx.close_window(id);
        }
        _ => {}
    }
}
