use std::borrow::Cow;

use blenderui::prelude::*;
use blenderui::vlist::{
    theme_palette, ItemPainter, ItemSource, Lines, List, ListState, Measurer, Message, Options, PaintSink, Palette, Record, Rect, Rgba, VecSource,
    SCROLLBAR_WIDTH,
};

use crate::theme;
pub mod syncing;

// for testing rn, maybe will standardize later.
const ROW: f32 = 76.0;
const LINE: f32 = 20.0;
const INSET: f32 = 8.0;
const TOP: f32 = 2.0;
const PAD: f32 = 12.0;
const AVATAR: f32 = 48.0;
const GAP: f32 = 16.0;
const TITLE: f32 = 16.0;
const PREVIEW: f32 = 14.0;
const PREVIEW_CHARS: usize = 100;

pub struct Rows {
    pal: Palette,
    selected: Signal<usize>,
    hovered: Option<u64>,
    active: Rgba,
    hover: Rgba,
    chip: Rgba,
    ink: Rgba,
    muted: Rgba,
}

impl Rows {
    fn themed(selected: Signal<usize>) -> Self {
        let mut pal = theme_palette();
        pal.back = theme::rgba("background");
        Self {
            pal,
            selected,
            hovered: None,
            active: theme::rgba("list.active.background"),
            hover: theme::rgba("list.hover.background"),
            chip: theme::rgba("secondary.background"),
            ink: theme::rgba("foreground"),
            muted: theme::rgba("muted.foreground"),
        }
    }

}

impl Measurer for Rows {
    fn font_size(&self) -> f32 {
        TITLE
    }

    fn line_height(&self) -> f32 {
        LINE
    }

    fn wrap_width(&self, _: &Record<'_>, _: f32) -> f32 {
        1.0e6
    }

    fn chrome(&self, _: &Record<'_>) -> f32 {
        ROW - LINE
    }
}

fn fit<'a>(sink: &mut dyn PaintSink, text: &'a str, size: f32, room: f32) -> Cow<'a, str> {
    if sink.text_width(text, size) <= room {
        Cow::Borrowed(text)
    } else {
        let cut = |k: usize| text.char_indices().nth(k).map_or(text.len(), |(i, _)| i);
        let (mut lo, mut hi) = (0, text.chars().count());
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            if sink.text_width(&format!("{}…", &text[..cut(mid)]), size) <= room {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        Cow::Owned(format!("{}…", &text[..cut(lo)]))
    }
}

impl ItemPainter for Rows {
    fn palette(&self) -> &Palette {
        &self.pal
    }

    fn item(&self, sink: &mut dyn PaintSink, r: Rect, rec: &Record<'_>, _: &Lines) {
        let card = Rect::new(r.x + INSET, r.y + TOP, r.w - SCROLLBAR_WIDTH - 2.0 * INSET, ROW - 2.0 * TOP);
        if rec.id == self.selected.get() as u64 + 1 {
            sink.round(card, 8.0, self.active);
        } else if self.hovered == Some(rec.id) {
            sink.round(card, 8.0, self.hover);
        }
        let (ax, ay) = (card.x + PAD, card.y + PAD);
        sink.round(Rect::new(ax, ay, AVATAR, AVATAR), AVATAR / 2.0, self.chip);
        let letter: String = rec.text.chars().next().map_or_else(|| "?".into(), |c| c.to_uppercase().collect());
        let lw = sink.text_width(&letter, 18.0);
        sink.text(ax + (AVATAR - lw) / 2.0, ay + AVATAR / 2.0, &letter, 18.0, self.ink);

        let x = ax + AVATAR + GAP;
        let room = card.x + card.w - PAD - x;
        let title = fit(sink, rec.text, TITLE, room);
        sink.text(x, ay + 12.0, &title, TITLE, self.ink);
        let preview = fit(sink, std::str::from_utf8(rec.data).unwrap_or(""), PREVIEW, room);
        sink.text(x, ay + 38.0, &preview, PREVIEW, self.muted);
    }

    fn skeleton(&self, sink: &mut dyn PaintSink, r: Rect, _: Option<&Record<'_>>) {
        sink.round(Rect::new(r.x + INSET + PAD, r.y + TOP + PAD, AVATAR, AVATAR), AVATAR / 2.0, self.chip.opacity(0.5));
    }
}

pub type Sidebar = Entity<ListState<VecSource, Rows>>;

pub fn new(cx: &mut App, selected: Signal<usize>) -> Sidebar {
    let opts = Options { stick_to_bottom: false, ..Options::default() };
    let list = List::new(VecSource::new(), Rows::themed(selected), 384.0, 600.0, opts).expect("an empty list");
    cx.new(|cx| ListState::new(list, cx))
}

pub fn hover(list: &mut List<VecSource, Rows>, item: Option<usize>) {
    list.style.hovered = item.and_then(|i| list.source.get(i)).map(|m| m.id);
}

#[must_use]
pub fn chat(list: &List<VecSource, Rows>, item: usize) -> Option<usize> {
    list.source.get(item).map(|m| m.id as usize - 1)
}

fn preview(last: &str) -> String {
    last.lines().next().unwrap_or("").chars().take(PREVIEW_CHARS).collect()
}

pub fn show(list: &mut List<VecSource, Rows>, at: usize, name: &str, last: &str) {
    list.source.push(Message { id: at as u64 + 1, text: name.into(), data: preview(last).into_bytes(), ..Message::default() });
    let _ = list.view.appended(1, name.len() as u64);
}

pub fn sync(list: &mut List<VecSource, Rows>, at: usize, name: &str, last: &str) {
    if at == list.source.len() {
        show(list, at, name, last);
    } else {
        if let Some(old) = list.source.get(at).filter(|m| m.text != name).map(|m| m.text.len() as u64) {
            list.source.set_text(at, name);
            list.view.edited(at, old, name.len() as u64);
        }
        list.source.set_data(at, preview(last).as_bytes());
    }
}
