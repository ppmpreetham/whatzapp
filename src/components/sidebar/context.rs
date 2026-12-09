use blenderui::prelude::*;

use crate::backend::event::{self, Mark};
use crate::components::popup::{height, popup};
use super::list::under;
use super::rows::mark;
use crate::hub::Hub;
use crate::{theme, utils};

#[derive(Clone)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub at: usize,
    pub live: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Act {
    Read(bool),
    Pin(bool),
    Archive(bool),
    Mute(bool),
    Lock(bool),
    Tags,
    Copy,
}

impl Act {
    const fn label(self) -> &'static str {
        match self {
            Self::Read(true) => "Mark as read",
            Self::Read(false) => "Mark as unread",
            Self::Pin(true) => "Pin to top",
            Self::Pin(false) => "Unpin",
            Self::Archive(true) => "Archive",
            Self::Archive(false) => "Unarchive",
            Self::Mute(true) => "Mute",
            Self::Mute(false) => "Unmute",
            Self::Lock(true) => "Lock chat",
            Self::Lock(false) => "Unlock chat",
            Self::Tags => "Tags",
            Self::Copy => "Copy number",
        }
    }

    fn run(self, hub: Hub, at: usize, w: &mut blenderui::Window, cx: &mut blenderui::App) {
        let Some(jid) = hub.inbox.with(|c| c.jid(at)) else { return };
        match self {
            Self::Read(on) => event::mark(&jid, Mark::Read(on)),
            Self::Pin(on) => event::mark(&jid, Mark::Pin(on)),
            Self::Archive(on) => event::mark(&jid, Mark::Archive(on)),
            Self::Mute(on) => event::mark(&jid, Mark::Mute(on)),
            Self::Lock(_) => hub.toggle(&jid, cx),
            Self::Tags => {
                hub.open(at);
                hub.tags.set(true);
            }
            Self::Copy => w.write_clipboard(&format!("+{}", utils::user(&jid))),
        }
    }
}

#[must_use]
pub fn opened(menu: Signal<Option<Point>>) -> bool {
    menu.with(|m| m.as_ref().is_some_and(|p| p.live))
}

pub fn shut(menu: Signal<Option<Point>>) {
    mark(0);
    menu.update(|m| m.iter_mut().for_each(|p| p.live = false));
}

#[must_use]
pub fn fit(y: f32, bound: f32) -> f32 {
    y.min(bound - height(7) - 8.0).max(0.0)
}

pub fn show(hub: Hub, (x, y): (f32, f32), w: &mut blenderui::Window, cx: &mut blenderui::App) {
    let found = hub.shown().zip(w.bounds_of("sidebar")).zip(w.bounds_of("chatlist")).and_then(|((rows, side), list)| {
        let at = (x < side.size.width).then(|| under(rows.read(cx), y - list.origin.y)).flatten()?;
        Some(Point { x, y: fit(y, side.size.height), at, live: true })
    });
    match found {
        Some(point) => {
            mark(point.at as u64 + 1);
            hub.menu.set(Some(point));
        }
        None => shut(hub.menu),
    }
    w.repaint();
}

#[component]
pub fn Context(hub: Hub, point: Point) {
    let Point { x, y, at, .. } = point;
    let rows: Vec<(Act, &'static str, bool)> = hub.inbox.with(|c| {
        c.list.get(at).map_or_else(Vec::new, |chat| {
            [(true, Act::Read(chat.unread > 0)), (true, Act::Pin(!chat.pinned())), (true, Act::Archive(!chat.archived())), (true, Act::Mute(!chat.muted())), (true, Act::Lock(!chat.locked())), (true, Act::Tags), (!utils::is_group(&chat.jid), Act::Copy)]
                .into_iter()
                .filter_map(|(on, act)| on.then_some((act, act.label(), false)))
                .collect()
        })
    });

    rsx! {
        <div class="absolute inset-0 z-20" style={theme::vars()} onClick={move |_, w, _| { shut(hub.menu); w.repaint(); }} onContextMenu={move |e, w, cx| show(hub, (e.position.x.0, e.position.y.0), w, cx)}>
            {popup((x, y), (0.0, 0.0), None, rows, move |act, w, cx| { act.run(hub, at, w, cx); shut(hub.menu); })}
        </div>
    }
}
