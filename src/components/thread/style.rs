use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::Instant;

use blenderui::vlist::{
    theme_palette, Align, ItemPainter, ItemSource, Lines, List, ListState, Measurer, PaintSink, Palette, Record, Rect, Rgba, VecSource, FLAG_HEADER, SCROLLBAR_WIDTH,
};

use super::clock::hhmm;
use super::dock::BUTTON;
use super::audio::{self, Audio};
use super::contact::{self, Contact};
use super::document::{self, Document};
use super::reply::{self, Reply};
use super::save;
use super::embed::{Embed, CARD};
use super::format;
use super::image::{Picture, INSET, UNDER};
use super::person::Person;
use super::poll;
use crate::backend::poll::Poll;
use crate::backend::model::State;
use crate::components::face;
use crate::needle;
use crate::prefs;
use crate::storage::avatars;
use crate::theme;

const FONT: f32 = 14.0;
const BASELINE: f32 = 0.36;
const LINE: f32 = 20.0;
const PAD_X: f32 = 12.0;
const PAD_Y: f32 = 8.0;
const SIDE: f32 = 16.0;
const RUN_GAP: f32 = 6.0;
const GAP: f32 = 2.0;
const RADIUS: f32 = 18.0;
const TAIL: f32 = 6.0;
const WIDEST: f32 = 0.78;
const TICKS: f32 = 24.0;
pub(super) const SMALL: f32 = 11.0;
const BUBBLE: f32 = 280.0;
const CHIP: f32 = 22.0;
const CHIP_GAP: f32 = 4.0;
const CHIP_LIFT: f32 = 9.0;
const CHIP_EDGE: f32 = 10.0;
const EDGE: f32 = 6.0;
const PIN: f32 = 16.0;
const QUIET: f32 = 0.75;
const PERSON: f32 = 28.0;
const PERSON_GAP: f32 = 8.0;
const INITIAL: f32 = 13.0;
const COMPOSER: f32 = 64.0;
const POP_MS: f32 = 200.0;
const FADE_MS: f32 = 300.0;

const FIGURE: char = '\u{2007}';
const FIGURES: [usize; 2] = [5, 8];
const TAGGED: usize = 7;
const EDITED: &str = "Edited ";

macro_rules! prune {
    ($style:expr, $first:expr, $($map:ident),+) => {
        $($style.$map.retain(|id, _| *id >= $first);)+
    };
}

#[must_use]
pub fn plain(text: &str) -> &str {
    text.trim_end_matches(FIGURE).trim_end()
}

pub(super) fn spaced(text: &str, mine: bool, edited: bool) -> String {
    if text.is_empty() {
        return String::new();
    }
    format!("{text} {}", FIGURE.to_string().repeat(FIGURES[usize::from(mine)] + if edited { TAGGED } else { 0 }))
}

pub(super) const MINE: u16 = 1;
pub const LINK: u32 = 4;
pub(super) const BASE: u64 = 1 << 32;
pub(super) const TAIL_AT: usize = 0;
const FAILED: Rgba = Rgba { r: 0.94, g: 0.27, b: 0.27, a: 1.0 };
pub(super) const STATE_AT: usize = 1;
pub(super) const PIN_AT: usize = 2;
pub(super) const LAST_AT: usize = 3;
pub(super) const BORN_AT: usize = 4;
pub(super) const TS_AT: usize = 8;
pub(super) const EDIT_AT: usize = 12;

pub(super) type Data = [u8; 13];
pub(super) type Spots = Rc<RefCell<HashMap<u64, Rect>>>;

fn data(rec: &Record<'_>) -> Data {
    Data::try_from(rec.data).unwrap_or_default()
}

pub(super) fn now_ms() -> u32 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u32 + 1_000_000
}

fn ease_out(t: f32, power: i32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(power)
}

fn pop(d: &Data) -> (f32, f32) {
    let born = u32::from_le_bytes([d[BORN_AT], d[BORN_AT + 1], d[BORN_AT + 2], d[BORN_AT + 3]]);
    let age = now_ms().saturating_sub(born) as f32;
    let rise = ease_out(age / POP_MS, 5);
    (6.0 * (1.0 - rise), 0.97 + 0.03 * rise)
}

fn ticks(sink: &mut dyn PaintSink, right: f32, cy: f32, count: u8, ink: Rgba) {
    for k in 0..count {
        let (x, y) = (right - 10.0 - 5.0 * f32::from(count - 1 - k), cy - 4.0);
        sink.line((x, y + 4.5), (x + 3.5, y + 8.0), ink, 1.5);
        sink.line((x + 3.5, y + 8.0), (x + 10.0, y), ink, 1.5);
    }
}

const fn gap(rec: &Record<'_>) -> f32 {
    if rec.flags & FLAG_HEADER != 0 { RUN_GAP } else { GAP }
}

pub struct Style {
    pal: Palette,
    selected: Option<u64>,
    mine: Rgba,
    theirs: Rgba,
    mine_ink: Rgba,
    ink: Rgba,
    muted: Rgba,
    read: Rgba,
    accent: Rgba,
    pub(super) pictures: HashMap<u64, Picture>,
    pub(super) embeds: HashMap<u64, Embed>,
    pub(super) polls: HashMap<u64, Poll>,
    pub(super) documents: HashMap<u64, Document>,
    pub(super) contacts: HashMap<u64, Contact>,
    pub(super) audios: HashMap<u64, Audio>,
    pub(super) replies: HashMap<u64, Reply>,
    pub(super) reactions: HashMap<u64, Vec<(String, u32)>>,
    pub(super) keys: HashMap<u64, String>,
    pub(super) names: HashMap<u64, Person>,
    pub(super) marks: HashMap<u64, Vec<format::Span>>,
    pub(super) raws: HashMap<u64, String>,
    pub(super) hovered: Option<u64>,
    pub(super) reach: Option<String>,
    shown: RefCell<HashMap<u64, Rect>>,
    links: RefCell<HashMap<u64, Vec<(Rect, u32)>>>,
    buttons: Rc<RefCell<HashMap<u64, Rect>>>,
}

impl Style {
    pub(super) fn themed() -> Self {
        let mut pal = theme_palette();
        pal.back = theme::rgba("background");
        Self {
            pal,
            selected: None,
            mine: theme::rgba("bubble.out.background"),
            theirs: theme::rgba("bubble.in.background"),
            mine_ink: theme::rgba("bubble.out.foreground"),
            ink: theme::rgba("foreground"),
            muted: theme::rgba("muted.foreground"),
            read: theme::rgba("base.blue"),
            accent: theme::rgba("primary.background"),
            pictures: HashMap::new(),
            embeds: HashMap::new(),
            polls: HashMap::new(),
            documents: HashMap::new(),
            contacts: HashMap::new(),
            audios: HashMap::new(),
            replies: HashMap::new(),
            reactions: HashMap::new(),
            keys: HashMap::new(),
            names: HashMap::new(),
            marks: HashMap::new(),
            raws: HashMap::new(),
            hovered: None,
            reach: None,
            shown: RefCell::new(HashMap::new()),
            links: RefCell::new(HashMap::new()),
            buttons: Rc::new(RefCell::new(HashMap::new())),
        }
    }

    fn toggle(&mut self, id: Option<u64>) {
        self.selected = if self.selected == id { None } else { id };
    }

    fn card(&self, rec: &Record<'_>) -> Option<&Embed> {
        self.embeds.get(&rec.id).filter(|_| prefs::LINKS.get() && (rec.sender == MINE || prefs::OTHERS.get()))
    }

    fn veil(p: &Picture) -> f32 {
        let now = now_ms();
        if p.loading {
            0.5 + 0.2 * (now as f32 / 220.0).sin()
        } else {
            0.5 * (1.0 - ease_out(now.saturating_sub(p.done) as f32 / FADE_MS, 3)) * f32::from(u8::from(p.done != 0))
        }
    }

    pub(super) fn track(&self, id: u64) -> Option<Rect> {
        self.links.borrow().get(&id)?.iter().find(|(_, part)| *part == audio::SEEK).map(|(r, _)| *r)
    }

    pub(super) fn retain(&mut self, first: u64) {
        prune!(self, first, pictures, embeds, polls, documents, contacts, audios, replies, reactions, keys, names, marks, raws);
    }

    pub(super) fn strip(&mut self, id: u64) {
        self.pictures.remove(&id);
        self.embeds.remove(&id);
        self.polls.remove(&id);
        self.documents.remove(&id);
        self.contacts.remove(&id);
        self.audios.remove(&id);
        self.replies.remove(&id);
    }

    fn badge(&self, sink: &mut dyn PaintSink, at: Rect, icon: &str, label: &str) {
        let text = if label.is_empty() { 0.0 } else { sink.text_width(label, SMALL + 1.0) + 14.0 };
        let (x, y) = (at.x + (at.w - 44.0 - text) / 2.0, at.y + at.h / 2.0);
        sink.round(Rect::new(x, y - 22.0, 44.0 + text, 44.0), 22.0, self.pal.back.opacity(0.6));
        if !icon.is_empty() {
            sink.image(Rect::new(x + 11.0, y - 11.0, 22.0, 22.0), icon);
        }
        if !label.is_empty() {
            sink.text(x + 44.0, y, label, SMALL + 1.0, Rgba::new(1.0, 1.0, 1.0, 1.0));
        }
    }

    pub(super) fn buttons(&self) -> Spots {
        Rc::clone(&self.buttons)
    }

    fn indent(&self, rec: &Record<'_>) -> f32 {
        if prefs::PEOPLE.get() && self.names.contains_key(&rec.id) { PERSON + PERSON_GAP } else { 0.0 }
    }

    fn solid(&self, rec: &Record<'_>) -> Option<f32> {
        let kinds = [self.pictures.get(&rec.id).map(|p| p.w + 2.0 * INSET), self.card(rec).map(|_| CARD + 2.0 * INSET), self.polls.get(&rec.id).map(|_| BUBBLE), self.documents.get(&rec.id).map(|_| BUBBLE), self.contacts.get(&rec.id).map(|_| BUBBLE), self.audios.get(&rec.id).map(|_| BUBBLE), self.replies.get(&rec.id).map(|_| reply::MIN)];
        kinds.into_iter().flatten().next()
    }

    fn tail(&self, rec: &Record<'_>) -> f32 {
        self.polls.get(&rec.id).map_or(0.0, |p| poll::height(p) + LINE)
    }

    fn apart(&self, rec: &Record<'_>) -> Option<f32> {
        if self.audios.contains_key(&rec.id) {
            return Some(audio::STAMP);
        }
        if self.contacts.contains_key(&rec.id) {
            return Some(contact::STAMP);
        }
        match (self.documents.contains_key(&rec.id) && rec.text.is_empty(), self.polls.contains_key(&rec.id)) {
            (true, _) => Some(document::STAMP),
            (_, true) => Some(PAD_Y + LINE / 2.0 + poll::FOOT),
            _ => None,
        }
    }

    fn base(&self, rec: &Record<'_>) -> f32 {
        self.apart(rec).unwrap_or(PAD_Y + LINE / 2.0)
    }

    fn below(&self, rec: &Record<'_>) -> f32 {
        if self.reactions.get(&rec.id).is_some_and(|r| !r.is_empty()) { CHIP - CHIP_LIFT + CHIP_GAP } else { 0.0 }
    }

    fn chips(&self, sink: &mut dyn PaintSink, rec: &Record<'_>, from: f32, top: f32, mine: bool, span: f32) {
        let Some(counts) = self.reactions.get(&rec.id) else { return };
        let labels: Vec<(String, f32, f32)> = counts
            .iter()
            .map(|(emoji, n)| {
                let label = if *n > 1 { format!("{emoji} {n}") } else { emoji.clone() };
                let text = sink.text_width(&label, SMALL + 2.0);
                (label, text, (text + 12.0).max(CHIP))
            })
            .collect();
        let total = labels.iter().map(|(_, _, w)| w + CHIP_GAP).sum::<f32>() - CHIP_GAP;
        let mut x = if mine { from + span - total - CHIP_EDGE } else { from + CHIP_EDGE };
        for (label, text, w) in &labels {
            sink.round(Rect::new(x, top, *w, CHIP), CHIP / 2.0, self.theirs);
            sink.ring(Rect::new(x, top, *w, CHIP), CHIP / 2.0, self.pal.back, 2.0);
            sink.text(x + (w - text) / 2.0, top + CHIP / 2.0, label, SMALL + 2.0, self.ink);
            x += w + CHIP_GAP;
        }
    }

    fn shift(&self, rec: &Record<'_>) -> f32 {
        self.replies.get(&rec.id).map_or(0.0, reply::height)
    }

    fn above(&self, rec: &Record<'_>) -> f32 {
        self.shift(rec)
            + match self.pictures.get(&rec.id) {
            Some(p) if rec.text.is_empty() => p.h + 2.0 * INSET - 2.0 * PAD_Y - LINE,
            Some(p) => p.h + INSET - PAD_Y + UNDER,
            None => match (self.documents.get(&rec.id), self.audios.get(&rec.id), self.contacts.contains_key(&rec.id)) {
                (Some(_), _, _) if rec.text.is_empty() => document::HEIGHT - LINE - 2.0 * PAD_Y,
                (Some(_), _, _) => document::END - PAD_Y,
                (_, Some(_), _) => audio::HEIGHT - LINE - 2.0 * PAD_Y,
                (_, _, true) => contact::HEIGHT - LINE - 2.0 * PAD_Y,
                _ => match self.card(rec) {
                    Some(e) => e.height() + INSET - PAD_Y + UNDER,
                    None if self.shift(rec) > 0.0 => INSET - PAD_Y,
                    None => 0.0,
                },
            },
        }
    }

    const fn selected(&self) -> Option<u64> {
        self.selected
    }
}

impl Measurer for Style {
    fn font_size(&self) -> f32 {
        FONT
    }

    fn line_height(&self) -> f32 {
        LINE
    }

    fn wrap_width(&self, rec: &Record<'_>, list_width: f32) -> f32 {
        let room = ((list_width - SCROLLBAR_WIDTH - 2.0 * SIDE - self.indent(rec)) * WIDEST - 2.0 * PAD_X).max(40.0);
        self.solid(rec).map_or(room, |w| (w - 2.0 * PAD_X).min(room))
    }

    fn chrome(&self, rec: &Record<'_>) -> f32 {
        2.0 * PAD_Y + gap(rec) + self.above(rec) + self.tail(rec) + self.below(rec) + if data(rec)[LAST_AT] != 0 { COMPOSER } else { 0.0 }
    }
}

impl ItemPainter for Style {
    fn palette(&self) -> &Palette {
        &self.pal
    }

    fn item(&self, sink: &mut dyn PaintSink, r: Rect, rec: &Record<'_>, lines: &Lines) {
        let d = data(rec);
        let mine = rec.sender == MINE;
        if self.selected == Some(rec.id) {
            sink.fill(r, self.pal.sel.opacity(0.25));
        }
        let picture = self.pictures.get(&rec.id);
        let bare = picture.is_some() && rec.text.is_empty();
        let loose = picture.is_some_and(|p| p.loose);
        let above = self.above(rec);
        let shift = self.shift(rec);
        let widest = (0..lines.count()).fold(0.0f32, |w, i| w.max(sink.text_width(lines.line(rec.text, i).trim_end_matches([' ', '\n']), FONT)));
        let state = State::from_repr(d[STATE_AT]).unwrap_or_default();
        let ticked = mine && state.sent();
        let unsent = mine && state == State::Sending;
        let mut digits = [0u8; 5];
        let stamp = match u32::from_le_bytes(d[TS_AT..EDIT_AT].try_into().unwrap_or_default()) {
            0 => "",
            ts => hhmm(ts, &mut digits),
        };
        let tag = if d[EDIT_AT] != 0 { EDITED } else { "" };
        let tag_w = if tag.is_empty() { 0.0 } else { sink.text_width(tag, SMALL) };
        let stamp_w = if stamp.is_empty() { 0.0 } else { sink.text_width(stamp, SMALL) + tag_w };
        let (w, h) = ((widest + 2.0 * PAD_X).max(self.solid(rec).unwrap_or(0.0)), lines.count() as f32 * LINE + 2.0 * PAD_Y + above + self.tail(rec));
        let x = if mine { r.x + r.w - SCROLLBAR_WIDTH - SIDE - w } else { r.x + SIDE + self.indent(rec) };
        let y = r.y + gap(rec) * 0.5;

        let (rise, scale) = pop(&d);
        let (bw, bh) = (w * scale, h * scale);
        let (bx, by) = (x + (w - bw) * 0.5, y + rise + (h - bh) * 0.5);
        let alpha = if unsent { 0.4 } else { 1.0 };
        let (base, ink) = if mine { (self.mine, self.mine_ink) } else { (self.theirs, self.ink) };
        let (fill, ink) = (base.opacity(alpha), ink.opacity(alpha));
        let quiet = ink.opacity(QUIET);

        if !loose {
            sink.round(Rect::new(bx, by, bw, bh), RADIUS * scale, fill);
        }
        if d[TAIL_AT] != 0 && alpha >= 1.0 && !bare {
            let q = RADIUS * scale;
            sink.round(Rect::new(if mine { bx + bw - q } else { bx }, by + bh - q, q, q), TAIL * scale, fill);
        }
        let mut hot = Vec::new();
        if let Some(r) = self.replies.get(&rec.id) {
            let at = reply::area(Rect::new(bx, by, bw, bh), INSET, r, scale);
            reply::draw(sink, at, r, scale, (ink, quiet, base));
            hot.push((at, reply::PART));
        }
        if let (Some(who), true, true) = (self.names.get(&rec.id), d[TAIL_AT] != 0, prefs::PEOPLE.get()) {
            let at = Rect::new(r.x + SIDE, by + bh - (PAD_Y + LINE / 2.0) * scale - PERSON / 2.0, PERSON, PERSON);
            avatars::face(&who.from, |path| face::draw(sink, at, &who.name, path, INITIAL));
        }
        if let Some(p) = picture {
            let at = Rect::new(bx + INSET * scale, by + (INSET + shift) * scale, bw - 2.0 * INSET * scale, p.h * scale);
            if p.shown().is_empty() {
                sink.round(at, 8.0, self.muted.opacity(0.25));
            } else {
                sink.image(at, p.shown());
            }
            if !loose {
                sink.round(at, 8.0, fill.opacity(Self::veil(p)));
                sink.ring(Rect::new(bx, by, bw, bh), RADIUS * scale, base, INSET * scale);
            }
            if !loose && !p.full() {
                let (icon, label) = if p.loading { ("", "") } else { ("public/icons/download.svg", p.tag.as_str()) };
                self.badge(sink, at, icon, label);
            }
            if p.video && p.full() {
                self.badge(sink, at, "public/icons/audio/play.svg", if p.gif { "GIF" } else { "" });
            }
            self.shown.borrow_mut().insert(rec.id, at);
        } else if let Some(e) = self.card(rec) {
            let at = Rect::new(bx + INSET * scale, by + (INSET + shift) * scale, bw - 2.0 * INSET * scale, e.height() * scale);
            e.draw(sink, at, scale, ink, quiet);
            hot.push((at, LINK));
            sink.ring(Rect::new(bx, by, bw, bh), RADIUS * scale, base, INSET * scale);
        } else if let Some(doc) = self.documents.get(&rec.id) {
            let at = document::area(Rect::new(bx, by + shift * scale, bw, bh), scale);
            document::draw(sink, at, doc, scale, ink, quiet, rec.text.is_empty().then_some((if ticked { TICKS } else { 0.0 } + stamp_w) * scale));
            hot.push((at, document::PART));
        } else if let Some(card) = self.contacts.get(&rec.id) {
            let at = contact::area(Rect::new(bx, by + shift * scale, bw, bh), scale);
            contact::draw(sink, at, card, scale, ink, self.read);
            hot.extend(contact::hot(at, scale));
        } else if let Some(clip) = self.audios.get(&rec.id) {
            let at = audio::area(Rect::new(bx, by + shift * scale, bw, bh), scale);
            audio::draw(sink, at, clip, scale, ink, quiet, self.accent);
            hot.extend(audio::hot(at, scale));
        }
        let marked = self.marks.get(&rec.id).map_or(&[][..], Vec::as_slice);
        let needle = needle::get();
        let inks = format::Inks { text: ink, link: self.read, shade: self.muted, needle: &needle };
        for i in 0..lines.count() {
            hot.extend(format::draw(sink, marked, rec.text, lines.line(rec.text, i).trim_end_matches(FIGURE), bx + PAD_X * scale, by + (PAD_Y + above + LINE * (i as f32 + 0.5)) * scale, FONT * scale, &inks));
        }
        if let Some(p) = self.polls.get(&rec.id) {
            let (top, inks) = (by + (PAD_Y + above + LINE * lines.count() as f32 + 4.0) * scale, poll::Inks { text: ink, muted: quiet, accent: self.accent, link: self.read });
            hot.extend(poll::draw(sink, Rect::new(bx + PAD_X * scale, top, bw - 2.0 * PAD_X * scale, poll::rows(p) * scale), p, scale, &inks));
            let foot = Rect::new(bx, by + bh - (PAD_Y + poll::FOOT) * scale, bw, poll::FOOT * scale);
            poll::foot(sink, foot, scale, &inks);
            hot.push((foot, poll::VOTES));
        }
        if self.kept(rec.id).is_some() {
            let at = save::area(Rect::new(bx, by, bw, bh), mine, scale);
            save::draw(sink, at, self.muted.opacity(0.35));
            hot.push((at, save::PART));
        }
        if !hot.is_empty() {
            self.links.borrow_mut().insert(rec.id, hot);
        }
        let (end, last) = if bare { (bx + bw - (INSET + 12.0) * scale, by + bh - (INSET + 15.0) * scale) } else { (bx + bw - PAD_X * scale, by + bh - (self.base(rec) - if self.apart(rec).is_none() { (FONT - SMALL) * BASELINE } else { 0.0 }) * scale) };
        let dim = match (state, bare) {
            (State::Failed, _) => FAILED,
            (_, true) => Rgba::new(1.0, 1.0, 1.0, 0.9 * alpha),
            _ => quiet,
        };
        let span = (if ticked { TICKS } else { 0.0 } + stamp_w) * scale;
        if bare && !stamp.is_empty() {
            sink.round(Rect::new(end - span - 6.0 * scale, last - 9.0 * scale, span + 12.0 * scale, 18.0 * scale), 9.0 * scale, Rgba::new(0.0, 0.0, 0.0, 0.45));
        }
        if !stamp.is_empty() {
            sink.text(end - span, last, tag, SMALL * scale, dim);
            sink.text(end - span + tag_w * scale, last, stamp, SMALL * scale, dim);
        }
        if ticked {
            let (count, tick) = match state {
                State::Sent => (1, dim),
                State::Read => (2, self.read),
                _ => (2, dim),
            };
            ticks(sink, end, last, count, tick);
        }
        self.chips(sink, rec, bx, by + bh - CHIP_LIFT, mine, bw);
        if self.hovered == Some(rec.id) {
            let aside = EDGE + if d[PIN_AT] != 0 { PIN + EDGE } else { 0.0 };
            let at = Rect::new(if mine { bx - BUTTON - aside } else { bx + bw + aside }, last - BUTTON / 2.0, BUTTON, BUTTON);
            sink.image(at, "public/icons/smile.svg");
            self.buttons.borrow_mut().insert(rec.id, at);
        }
        if d[PIN_AT] != 0 {
            let at = if mine { x - PIN - 4.0 } else { x + w + 4.0 };
            sink.image(Rect::new(at, y + rise + (h - PIN) * 0.5, PIN, PIN), "public/icons/pin.svg");
        }
    }

    fn hit(&self, _: Rect, rec: &Record<'_>, _: &Lines, x: f32, y: f32) -> u32 {
        let inside = |r: &Rect| x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h;
        let over = |shapes: &RefCell<HashMap<u64, Rect>>| shapes.borrow().get(&rec.id).is_some_and(inside);
        match self.pictures.get(&rec.id).filter(|_| over(&self.shown)) {
            Some(p) if p.full() => 3,
            Some(_) => 1,
            None if self.hovered == Some(rec.id) && over(&self.buttons) => 2,
            None => self.links.borrow().get(&rec.id).and_then(|v| v.iter().find(|(r, _)| inside(r))).map_or(0, |&(r, part)| if part == audio::SEEK { audio::SEEK + ((x - r.x) / r.w * 1000.0).clamp(0.0, 1000.0) as u32 } else { part }),
        }
    }

    fn skeleton(&self, sink: &mut dyn PaintSink, r: Rect, _: Option<&Record<'_>>) {
        sink.round(Rect::new(r.x + SIDE, r.y + GAP, 120.0, 24.0), 12.0, self.theirs.opacity(0.4));
    }
}

pub fn select(i: usize, list: &mut List<VecSource, Style>) {
    let id = list.source.id_at(i);
    list.style.toggle(id);
}

pub fn reveal(list: &mut List<VecSource, Style>, i: usize) {
    list.style.selected = list.source.id_at(i);
    list.view.jump_to(i, Align::Center);
}

#[must_use]
pub fn copy(state: &ListState<VecSource, Style>) -> Option<String> {
    let i = state.source.index_of(state.style.selected()?)?;
    state.source.get(i).map(|m| plain(&m.text).into())
}
