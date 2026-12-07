use std::borrow::Cow;
use std::time::Instant;

use blenderui::prelude::*;
use blenderui::vlist::{theme_palette, ItemPainter, Lines, Measurer, PaintSink, Palette, Record, Rect, Rgba, SCROLLBAR_WIDTH};

use crate::components::face;
use crate::{prefs, theme};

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
const PIN: f32 = 16.0;
const SMALL: f32 = 12.0;
const BADGE: f32 = 20.0;
const SPACE: f32 = 6.0;
const FADE_MS: f32 = 160.0;

pub struct Rows {
    pal: Palette,
    selected: Signal<usize>,
    pub(super) hovered: Option<u64>,
    pub(super) left: Option<u64>,
    pub(super) row: Option<usize>,
    pub(super) from: Option<usize>,
    pub(super) since: Instant,
    active: Rgba,
    accent: Rgba,
    onaccent: Rgba,
    hover: Rgba,
    chip: Rgba,
    ink: Rgba,
    muted: Rgba,
}

impl Rows {
    pub(super) fn themed(selected: Signal<usize>) -> Self {
        let mut pal = theme_palette();
        pal.back = theme::rgba("background");
        Self {
            pal,
            selected,
            hovered: None,
            left: None,
            row: None,
            from: None,
            since: Instant::now(),
            active: theme::rgba("list.active.background"),
            accent: theme::rgba("primary.background"),
            onaccent: theme::rgba("primary.foreground"),
            hover: theme::rgba("list.hover.background"),
            chip: theme::rgba("secondary.background"),
            ink: theme::rgba("foreground"),
            muted: theme::rgba("muted.foreground"),
        }
    }

}

impl Rows {
    fn glow(&self, id: u64) -> Option<(f32, f32)> {
        let t = (self.since.elapsed().as_secs_f32() * 1000.0 / FADE_MS).min(1.0);
        let t = 1.0 - (1.0 - t).powi(3);
        let glide = prefs::GLIDE.get().then_some(()).and(self.from).zip(self.row);
        match (self.hovered == Some(id), self.left == Some(id) && glide.is_none()) {
            (true, _) => Some(glide.map_or((t, 0.0), |(from, row)| (1.0, (from as f32 - row as f32) * ROW * (1.0 - t)))),
            (_, true) => Some((1.0 - t, 0.0)),
            _ => None,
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
        } else if let Some((glow, lift)) = self.glow(rec.id) {
            sink.round(Rect::new(card.x, card.y + lift, card.w, card.h), 8.0, self.hover.opacity(glow));
        }
        let (ax, ay) = (card.x + PAD, card.y + PAD);
        let mut parts = std::str::from_utf8(rec.data).unwrap_or("").split('\0');
        let (preview, avatar) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        let (pinned, unread, muted, when) = (parts.next() == Some("1"), parts.next().and_then(|n| n.parse::<u32>().ok()).unwrap_or(0), parts.next() == Some("1"), parts.next().unwrap_or(""));
        face::draw(sink, Rect::new(ax, ay, AVATAR, AVATAR), rec.text, Some(avatar).filter(|a| !a.is_empty()), 18.0);

        let (x, right) = (ax + AVATAR + GAP, card.x + card.w - PAD);
        let stamp = sink.text_width(when, SMALL);
        let title = fit(sink, rec.text, TITLE, right - x - stamp - SPACE);
        sink.text(x, ay + 12.0, &title, TITLE, self.ink);
        sink.text(right - stamp, ay + 12.0, when, SMALL, if unread > 0 && !muted { self.accent } else { self.muted });

        let cy = ay + 38.0;
        let mut edge = right;
        if unread > 0 {
            let count = unread.min(999).to_string();
            let tw = sink.text_width(&count, SMALL);
            let w = (tw + 12.0).max(BADGE);
            sink.round(Rect::new(edge - w, cy - BADGE / 2.0, w, BADGE), BADGE / 2.0, if muted { self.chip } else { self.accent });
            sink.text(edge - w + (w - tw) / 2.0, cy, &count, SMALL, if muted { self.ink } else { self.onaccent });
            edge -= w + SPACE;
        } else if pinned {
            sink.image(Rect::new(edge - PIN, cy - PIN / 2.0, PIN, PIN), "public/icons/pin.svg");
            edge -= PIN + SPACE;
        }
        if muted {
            sink.image(Rect::new(edge - PIN, cy - PIN / 2.0, PIN, PIN), "public/icons/mute.svg");
            edge -= PIN + SPACE;
        }
        let preview = fit(sink, preview, PREVIEW, edge - x);
        sink.text(x, cy, &preview, PREVIEW, self.muted);
    }

    fn skeleton(&self, sink: &mut dyn PaintSink, r: Rect, _: Option<&Record<'_>>) {
        sink.round(Rect::new(r.x + INSET + PAD, r.y + TOP + PAD, AVATAR, AVATAR), AVATAR / 2.0, self.chip.opacity(0.5));
    }
}
