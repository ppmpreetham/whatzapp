use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Instant;

use blenderui::prelude::*;
use blenderui::vlist::{
    theme_palette, ItemPainter, ItemSource, Lines, List, ListState, ListView, Measurer, Message, Options, PaintSink, Palette, Record, Rect, Rgba,
    VecSource, FLAG_HEADER, SCROLLBAR_WIDTH,
};

use crate::backend::event::Row;
use crate::components::sidebar::{self, Sidebar};
use crate::theme;

pub mod file;
mod source;

use source::{Sample, Source};

const FONT: f32 = 14.0;
const LINE: f32 = 20.0;
const PAD_X: f32 = 12.0;
const PAD_Y: f32 = 8.0;
const SIDE: f32 = 16.0;
const RUN_GAP: f32 = 6.0;
const GAP: f32 = 2.0;
const RADIUS: f32 = 18.0;
const TAIL: f32 = 6.0;
const WIDEST: f32 = 0.78;
const STATUS_FONT: f32 = 12.0;
const STATUS_H: f32 = 16.0;
const PIN: f32 = 16.0;
const COMPOSER: f32 = 64.0;
const POP_MS: f32 = 200.0;

const MINE: u16 = 1;
const BASE: u64 = 1 << 32;
const TAIL_AT: usize = 0;
const STATUS_AT: usize = 1;
const PIN_AT: usize = 2;
const LAST_AT: usize = 3;
const BORN_AT: usize = 4;

const PENDING_AT: usize = 8;

type Data = [u8; 9];

fn data(rec: &Record<'_>) -> Data {
    Data::try_from(rec.data).unwrap_or_default()
}

fn now_ms() -> u32 {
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
}

impl Style {
    fn themed() -> Self {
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
        }
    }

    fn toggle(&mut self, id: Option<u64>) {
        self.selected = if self.selected == id { None } else { id };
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

    fn wrap_width(&self, _: &Record<'_>, list_width: f32) -> f32 {
        ((list_width - SCROLLBAR_WIDTH - 2.0 * SIDE) * WIDEST - 2.0 * PAD_X).max(40.0)
    }

    fn chrome(&self, rec: &Record<'_>) -> f32 {
        2.0 * PAD_Y + gap(rec) + if data(rec)[STATUS_AT] != 0 { STATUS_H } else { 0.0 } + if data(rec)[LAST_AT] != 0 { COMPOSER } else { 0.0 }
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
        let widest = (0..lines.count()).fold(0.0f32, |w, i| w.max(sink.text_width(lines.line(rec.text, i).trim_end(), FONT)));
        let (w, h) = (widest + 2.0 * PAD_X, lines.count() as f32 * LINE + 2.0 * PAD_Y);
        let x = if mine { r.x + r.w - SCROLLBAR_WIDTH - SIDE - w } else { r.x + SIDE };
        let y = r.y + gap(rec) * 0.5;

        let (rise, scale) = pop(&d);
        let (bw, bh) = (w * scale, h * scale);
        let (bx, by) = (x + (w - bw) * 0.5, y + rise + (h - bh) * 0.5);
        let alpha = if d[PENDING_AT] != 0 { 0.4 } else { 1.0 };
        let (fill, ink) = if mine { (self.mine, self.mine_ink) } else { (self.theirs, self.ink) };
        let (fill, ink) = (fill.opacity(alpha), ink.opacity(alpha));

        sink.round(Rect::new(bx, by, bw, bh), RADIUS * scale, fill);
        if d[TAIL_AT] != 0 && alpha >= 1.0 {
            let q = RADIUS * scale;
            sink.round(Rect::new(if mine { bx + bw - q } else { bx }, by + bh - q, q, q), TAIL * scale, fill);
        }
        for i in 0..lines.count() {
            sink.text(bx + PAD_X * scale, by + (PAD_Y + LINE * (i as f32 + 0.5)) * scale, lines.line(rec.text, i), FONT * scale, ink);
        }
        if d[PIN_AT] != 0 {
            let at = if mine { x - PIN - 4.0 } else { x + w + 4.0 };
            sink.image(Rect::new(at, y + rise + (h - PIN) * 0.5, PIN, PIN), "public/icons/pin.svg");
        }
        if d[STATUS_AT] != 0 {
            let label = "Delivered";
            let lw = sink.text_width(label, STATUS_FONT);
            sink.text(x + w - lw, y + rise + h + STATUS_H * 0.5, label, STATUS_FONT, self.muted.opacity(alpha));
        }
    }

    fn skeleton(&self, sink: &mut dyn PaintSink, r: Rect, _: Option<&Record<'_>>) {
        sink.round(Rect::new(r.x + SIDE, r.y + GAP, 120.0, 24.0), 12.0, self.theirs.opacity(0.4));
    }
}

pub fn select(i: usize, list: &mut List<Source, Style>) {
    let id = list.source.id_at(i);
    list.style.toggle(id);
}

#[must_use]
pub fn copy(state: &ListState<Source, Style>) -> Option<String> {
    let i = state.source.index_of(state.style.selected()?)?;
    state.source.text_of(i)
}

pub type Thread = Entity<ListState<Source, Style>>;

fn new_thread(cx: &mut App, source: Source) -> Thread {
    let opts = Options { start_at_end: true, ..Options::default() };
    let list = List::new(source, Style::themed(), 600.0, 400.0, opts).expect("a list");
    cx.new(|cx| ListState::new(list, cx))
}

fn tweak(v: &mut VecSource, view: &mut ListView, i: usize, change: impl FnOnce(&mut Data)) {
    if let Some(m) = v.get(i) {
        let mut d = Data::try_from(m.data.as_slice()).unwrap_or_default();
        let bytes = m.text.len() as u64;
        change(&mut d);
        v.set_data(i, &d);
        view.edited(i, bytes, bytes);
    }
}

fn append(list: &mut List<Source, Style>, row: Row) {
    let List { source: Source::Stored(v), view, .. } = list else { return };
    let n = v.len();
    let (mine, text) = (row.mine, row.text);
    let sender = u16::from(mine);
    let first = n == 0 || v.get(n - 1).is_some_and(|p| p.sender != sender);
    if n > 0 {
        tweak(v, view, n - 1, |d| {
            d[LAST_AT] = 0;
            if !first {
                d[TAIL_AT] = 0;
            }
        });
    }
    if mine && let Some(i) = (0..n).rev().find(|&i| v.get(i).is_some_and(|m| m.sender == MINE)) {
        tweak(v, view, i, |d| d[STATUS_AT] = 0);
    }
    let mut d = Data::default();
    d[TAIL_AT] = 1;
    d[LAST_AT] = 1;
    d[STATUS_AT] = u8::from(mine);
    d[PIN_AT] = u8::from(row.pin);
    d[BORN_AT..PENDING_AT].copy_from_slice(&now_ms().to_le_bytes());
    let bytes = text.len() as u64;
    v.push(Message { id: v.get(n.wrapping_sub(1)).map_or(BASE, |m| m.id + 1), sender, flags: if first { FLAG_HEADER } else { 0 }, text, data: d.to_vec(), ..Message::default() });
    let _ = view.appended(1, bytes);
}

fn prepend(list: &mut List<Source, Style>, rows: &[Row]) -> Option<u64> {
    let List { source: Source::Stored(v), view, .. } = list else { return None };
    let base = v.get(0).map_or(BASE, |m| m.id) - rows.len() as u64;
    let sender = |i: usize| rows.get(i).map(|r| u16::from(r.mine)).or_else(|| v.get(0).filter(|_| i == rows.len()).map(|m| m.sender));
    let messages: Vec<Message> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let mut d = Data::default();
            d[TAIL_AT] = u8::from(sender(i + 1) != sender(i));
            d[PIN_AT] = u8::from(row.pin);
            let head = i.checked_sub(1).and_then(sender) != sender(i);
            Message { id: base + i as u64, sender: u16::from(row.mine), flags: if head { FLAG_HEADER } else { 0 }, text: row.text.clone(), data: d.to_vec(), ..Message::default() }
        })
        .collect();
    let bytes = messages.iter().map(|m| m.text.len() as u64).sum();
    v.prepend(messages);
    let _ = view.prepended(rows.len(), bytes);
    Some(base)
}

fn mark(list: &mut List<Source, Style>, i: usize, at: usize, on: bool) {
    if let List { source: Source::Stored(v), view, .. } = list {
        tweak(v, view, i, |d| d[at] = u8::from(on));
    }
}

#[derive(Clone)]
pub struct Chat {
    pub jid: String,
    ids: HashMap<String, u64>,
    pub name: String,
    pub last: SharedString,
    pub thread: Thread,
}

#[derive(Clone)]
pub struct Chats {
    pub list: Vec<Chat>,
    pub sidebar: Option<Sidebar>,
    selected: Signal<usize>,
}

impl Chats {
    #[must_use]
    pub const fn new(selected: Signal<usize>) -> Self {
        Self { list: Vec::new(), sidebar: None, selected }
    }
}

pub fn push(chats: &mut Chats, cx: &mut App, jid: String, name: String, row: Row) {
    if !row.id.is_empty() && chats.list.iter().any(|c| c.jid == jid && c.ids.contains_key(&row.id)) {
        return;
    }
    let at = chats.list.iter().position(|c| c.jid == jid).unwrap_or_else(|| {
        let name = jid.split('@').next().unwrap_or_default().to_string();
        chats.list.push(Chat { jid, ids: HashMap::new(), name, last: SharedString::default(), thread: new_thread(cx, Source::Stored(VecSource::new())) });
        chats.list.len() - 1
    });
    let chat = &mut chats.list[at];
    if !name.is_empty() {
        chat.name = name;
    }
    chat.last = row.text.clone().into();
    let id = row.id.clone();
    let record = chat.thread.update(cx, |state, cx| {
        append(state, row);
        cx.notify();
        state.source.id_at(state.source.len() - 1)
    });
    if let (Some(record), false) = (record, id.is_empty()) {
        chat.ids.insert(id, record);
    }
    let sidebar = *chats.sidebar.get_or_insert_with(|| sidebar::new(cx, chats.selected));
    sidebar.update(cx, |state, cx| {
        sidebar::sync(state, at, &chat.name, &chat.last);
        cx.notify();
    });
}

fn flag(chats: &mut Chats, cx: &mut App, jid: &str, id: &str, at: usize, on: bool) {
    let found = chats.list.iter().find(|c| c.jid == jid).and_then(|c| Some((c.thread, *c.ids.get(id)?)));
    if let Some((thread, record)) = found {
        thread.update(cx, |state, cx| {
            if let Some(i) = state.source.index_of(record) {
                mark(state, i, at, on);
            }
            cx.notify();
        });
    }
}

pub fn pin(chats: &mut Chats, cx: &mut App, jid: &str, id: &str, on: bool) {
    flag(chats, cx, jid, id, PIN_AT, on);
}

pub fn pending(chats: &mut Chats, cx: &mut App, jid: String, row: Row) {
    let (chat, id) = (jid.clone(), row.id.clone());
    push(chats, cx, jid, String::new(), row);
    flag(chats, cx, &chat, &id, PENDING_AT, true);
}

pub fn sent(chats: &mut Chats, cx: &mut App, jid: &str, id: &str) {
    flag(chats, cx, jid, id, PENDING_AT, false);
}

pub fn older(chats: &mut Chats, cx: &mut App, jid: &str, rows: &[Row]) {
    if let Some(chat) = chats.list.iter_mut().find(|c| c.jid == jid) {
        let base = chat.thread.update(cx, |state, cx| {
            cx.notify();
            prepend(state, rows)
        });
        if let Some(base) = base {
            chat.ids.extend(rows.iter().enumerate().filter(|(_, r)| !r.id.is_empty()).map(|(i, r)| (r.id.clone(), base + i as u64)));
        }
    }
}

#[must_use]
pub fn loaded(chats: &Chats, cx: &App, jid: &str) -> usize {
    chats.list.iter().find(|c| c.jid == jid).map_or(0, |c| c.thread.read(cx).source.len())
}

const NAMES: [&str; 8] = ["Alice Johnson", "Bob", "Family group", "Work chat", "Mum", "College friends", "Flat 4B", "Gym buddies"];

pub fn sample(chats: &mut Chats, cx: &mut App, count: usize, len: usize) {
    let rows = *chats.sidebar.get_or_insert_with(|| sidebar::new(cx, chats.selected));
    for k in 0..count {
        let source = Sample::new(k as u64, len);
        let mut last = String::new();
        source.text(len - 1, &mut last);
        let name = format!("{} {}", NAMES[k % NAMES.len()], k + 1);
        rows.update(cx, |state, cx| {
            sidebar::sync(state, k, &name, &last);
            cx.notify();
        });
        chats.list.push(Chat { jid: format!("{k}@sample"), ids: HashMap::new(), name, last: last.into(), thread: new_thread(cx, Source::Sample(source)) });
    }
}
