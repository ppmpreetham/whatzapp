use blenderui::prelude::*;
use blenderui::vlist::{theme_palette, variable_list, ItemPainter, Lines, List, ListState, Message, Options, PaintSink, Palette, Record, Rect, Rgba, VecSource, SCROLLBAR_WIDTH};

use super::face;
use super::plain::{self, clear};
use super::thread::{name as called, Chats};
use crate::storage::avatars;
use crate::theme;
use crate::utils;

const ROW: f32 = 60.0;
const LINE: f32 = 20.0;
const PAD: f32 = 20.0;
const AVATAR: f32 = 40.0;
const GAP: f32 = 14.0;
const TITLE: f32 = 15.0;
const SMALL: f32 = 12.0;
const TAG: &str = "Group admin";
const WIDTH: f32 = 380.0;
const HEIGHT: f32 = 480.0;

type Members = Entity<ListState<VecSource, Roll>>;

#[derive(Clone, Copy)]
pub struct Crew {
    pub open: Signal<bool>,
    list: Signal<Option<Members>>,
}

impl Crew {
    #[must_use]
    pub fn create() -> Self {
        Self { open: use_signal(false), list: use_signal(None) }
    }

    pub fn show(self, cx: &mut App, inbox: Signal<Chats>, chat: usize) {
        let mut people: Vec<(String, String, String, bool, bool)> = inbox.with(|c| {
            let roster = c.list.get(chat).map(|c| c.roster.as_slice()).unwrap_or_default();
            roster.iter().map(|m| (m.jid.clone(), if m.me { "You".into() } else { called(&m.jid) }, m.label.clone(), m.admin, m.me)).collect()
        });
        people.sort_by_cached_key(|(jid, name, _, admin, me)| (!*me, !*admin, name == utils::user(jid), name.to_lowercase()));
        let members = self.list.get().unwrap_or_else(|| {
            let list = List::new(VecSource::new(), Roll::themed(), WIDTH, HEIGHT, Options { stick_to_bottom: false, ..Options::default() }).expect("an empty list");
            let made = cx.new(|cx| ListState::new(list, cx));
            self.list.set(Some(made));
            made
        });
        members.update(cx, |state, cx| {
            clear(state);
            for (at, (jid, name, label, admin, _)) in people.into_iter().enumerate() {
                let data = format!("{label}\0{}\0{}", u8::from(admin), avatars::find(&jid).unwrap_or_default()).into_bytes();
                state.source.push(Message { id: at as u64 + 1, text: name.as_str().into(), data, ..Message::default() });
                let _ = state.view.appended(1, name.len() as u64);
            }
            state.view.scroll_to_offset(0.0);
            cx.notify();
        });
        self.open.set(true);
    }
}

pub struct Roll {
    pal: Palette,
    ink: Rgba,
    muted: Rgba,
}

impl Roll {
    fn themed() -> Self {
        let mut pal = theme_palette();
        pal.back = theme::rgba("secondary.background");
        Self { pal, ink: theme::rgba("foreground"), muted: theme::rgba("muted.foreground") }
    }
}

plain::rows!(Roll, TITLE, LINE, ROW);

impl ItemPainter for Roll {
    fn palette(&self) -> &Palette {
        &self.pal
    }

    fn item(&self, sink: &mut dyn PaintSink, r: Rect, rec: &Record<'_>, _: &Lines) {
        let mut parts = std::str::from_utf8(rec.data).unwrap_or("").split('\0');
        let (label, admin, avatar) = (parts.next().unwrap_or(""), parts.next() == Some("1"), parts.next().unwrap_or(""));
        let (mid, right) = (r.y + ROW / 2.0, r.x + r.w - SCROLLBAR_WIDTH - PAD);
        face::draw(sink, Rect::new(r.x + PAD, mid - AVATAR / 2.0, AVATAR, AVATAR), rec.text, Some(avatar).filter(|a| !a.is_empty()), 16.0);
        let x = r.x + PAD + AVATAR + GAP;
        let tag = if admin { sink.text_width(TAG, SMALL) + 16.0 } else { 0.0 };
        if admin {
            sink.round(Rect::new(right - tag, mid - 10.0, tag, 20.0), 10.0, self.muted.opacity(0.15));
            sink.text(right - tag + 8.0, mid, TAG, SMALL, self.muted);
        }
        let room = right - x - tag - if admin { GAP } else { 0.0 };
        let top = if label.is_empty() { mid } else { mid - 9.0 };
        let name = face::fit(sink, rec.text, TITLE, room);
        sink.text(x, top, &name, TITLE, self.ink);
        if !label.is_empty() {
            let label = face::fit(sink, label, SMALL, room);
            sink.text(x, mid + 10.0, &label, SMALL, self.muted);
        }
    }

    fn skeleton(&self, sink: &mut dyn PaintSink, r: Rect, _: Option<&Record<'_>>) {
        sink.round(Rect::new(r.x + PAD, r.y + (ROW - AVATAR) / 2.0, AVATAR, AVATAR), AVATAR / 2.0, self.muted.opacity(0.2));
    }
}

#[component]
pub fn Roster(inbox: Signal<Chats>, selected: Signal<usize>, crew: Crew) {
    let count = inbox.with(|c| c.list.get(selected.get()).map_or(0, |c| c.roster.len()));
    let open = crew.open;

    rsx! {
        <div class="absolute inset-0 z-30 flex items-center justify-center" style={format!("background-color:rgba(0,0,0,0.55);{}", theme::vars())} onClick={move |_, w, _| { open.set(false); w.repaint(); }}>
            <div class="w-[380px] max-h-[80%] flex flex-col rounded-2xl overflow-hidden shadow-2xl bg-[color:var(--wz-surface)] text-[color:var(--wz-fg)]" onClick={move |_, _, cx| cx.stop_propagation()}>
                <div class="shrink-0 px-5 pt-5 pb-2 text-base font-semibold">{format!("{count} member{}", if count == 1 { "" } else { "s" })}</div>
                <div class="h-[480px] max-h-full min-h-0">
                    {crew.list.get().map(|list| rsx! { {variable_list(&list).size_full()} })}
                </div>
            </div>
        </div>
    }
}
