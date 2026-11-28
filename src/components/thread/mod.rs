use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Instant;

use blenderui::prelude::*;
use blenderui::vlist::{
    theme_palette, ItemPainter, ItemSource, Lines, List, ListState, ListView, Measurer, Message, Options, PaintSink, Palette, Record, Rect, Rgba,
    VecSource, FLAG_HEADER, SCROLLBAR_WIDTH,
};

use crate::backend::event::{Row, State};
use crate::components::sidebar::{self, Sidebar};
use crate::theme;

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
const TICKS: f32 = 24.0;
const PIN: f32 = 16.0;
const COMPOSER: f32 = 64.0;
const POP_MS: f32 = 200.0;

const MINE: u16 = 1;
const BASE: u64 = 1 << 32;
const TAIL_AT: usize = 0;
const STATE_AT: usize = 1;
const PIN_AT: usize = 2;
const LAST_AT: usize = 3;
const BORN_AT: usize = 4;


type Data = [u8; 8];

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
            read: theme::rgba("base.blue"),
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
        2.0 * PAD_Y + gap(rec) + if data(rec)[LAST_AT] != 0 { COMPOSER } else { 0.0 }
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
        let state = State::from_repr(d[STATE_AT]).unwrap_or_default();
        let room = if state > State::Pending { TICKS } else { 0.0 };
        let (w, h) = (widest + 2.0 * PAD_X + room, lines.count() as f32 * LINE + 2.0 * PAD_Y);
        let x = if mine { r.x + r.w - SCROLLBAR_WIDTH - SIDE - w } else { r.x + SIDE };
        let y = r.y + gap(rec) * 0.5;

        let (rise, scale) = pop(&d);
        let (bw, bh) = (w * scale, h * scale);
        let (bx, by) = (x + (w - bw) * 0.5, y + rise + (h - bh) * 0.5);
        let alpha = if state == State::Pending { 0.4 } else { 1.0 };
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
        if mine && state > State::Pending {
            let (count, tick) = match state {
                State::Sent => (1, self.muted),
                State::Read => (2, self.read),
                _ => (2, self.muted),
            };
            ticks(sink, bx + bw - PAD_X * scale, by + (PAD_Y + LINE * (lines.count() as f32 - 0.5)) * scale, count, tick);
        }
        if d[PIN_AT] != 0 {
            let at = if mine { x - PIN - 4.0 } else { x + w + 4.0 };
            sink.image(Rect::new(at, y + rise + (h - PIN) * 0.5, PIN, PIN), "public/icons/pin.svg");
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
    let mut d = Data::default();
    d[TAIL_AT] = 1;
    d[LAST_AT] = 1;
    d[PIN_AT] = u8::from(row.pin);
    d[STATE_AT] = row.state as u8;
    d[BORN_AT..].copy_from_slice(&now_ms().to_le_bytes());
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
            d[STATE_AT] = row.state as u8;
            let head = i.checked_sub(1).and_then(sender) != sender(i);
            Message { id: base + i as u64, sender: u16::from(row.mine), flags: if head { FLAG_HEADER } else { 0 }, text: row.text.clone(), data: d.to_vec(), ..Message::default() }
        })
        .collect();
    let bytes = messages.iter().map(|m| m.text.len() as u64).sum();
    v.prepend(messages);
    let _ = view.prepended(rows.len(), bytes);
    Some(base)
}

#[derive(Clone)]
pub struct Chat {
    pub jid: String,
    ids: HashMap<String, u64>,
    pub name: String,
    pub last: SharedString,
    pub avatar: SharedString,
    pub unread: u32,
    pub archived: bool,
    pub pinned: bool,
    asked: bool,
    ts: u64,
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

pub fn push(chats: &mut Chats, cx: &mut App, jid: String, name: &str, row: Row) {
    if !row.id.is_empty() && chats.list.iter().any(|c| c.jid == jid && c.ids.contains_key(&row.id)) {
        return;
    }
    let at = chats.list.iter().position(|c| c.jid == jid).unwrap_or_else(|| {
        let name = jid.split('@').next().unwrap_or_default().to_string();
        chats.list.push(Chat { jid, ids: HashMap::new(), name, last: SharedString::default(), avatar: SharedString::default(), unread: 0, archived: false, pinned: false, asked: false, ts: 0, thread: new_thread(cx, Source::Stored(VecSource::new())) });
        chats.list.len() - 1
    });
    let chat = &mut chats.list[at];
    if !name.is_empty() {
        chat.name = tidy(name);
    }
    let fresh = row.ts >= chat.ts;
    if fresh {
        chat.last = row.text.clone().into();
    }
    chat.ts = chat.ts.max(row.ts);
    let id = row.id.clone();
    let record = chat.thread.update(cx, |state, cx| {
        append(state, row);
        cx.notify();
        state.source.id_at(state.source.len() - 1)
    });
    if let (Some(record), false) = (record, id.is_empty()) {
        chat.ids.insert(id, record);
    }
    let to = if fresh && at > 0 { place(chats, at) } else { at };
    redraw(chats, cx, at.min(to), at.max(to));
}

fn place(chats: &mut Chats, at: usize) -> usize {
    let chat = chats.list.remove(at);
    let to = chats.list.iter().take_while(|c| (c.pinned, c.ts) >= (chat.pinned, chat.ts)).count();
    chats.list.insert(to, chat);
    let now = chats.selected.get();
    let kept = if now > at { now - 1 } else { now };
    chats.selected.set(if now == at { to } else if kept >= to { kept + 1 } else { kept });
    to
}

fn redraw(chats: &mut Chats, cx: &mut App, lo: usize, hi: usize) {
    let sidebar = *chats.sidebar.get_or_insert_with(|| sidebar::new(cx, chats.selected));
    sidebar.update(cx, |state, cx| {
        for (k, chat) in chats.list.iter().enumerate().take(hi + 1).skip(lo) {
            sidebar::sync(state, k, &chat.name, &chat.last, &chat.avatar);
        }
        cx.notify();
    });
}

fn mark(list: &mut List<Source, Style>, i: usize, change: impl FnOnce(&mut Data)) {
    if let List { source: Source::Stored(v), view, .. } = list {
        tweak(v, view, i, change);
    }
}

fn flag(chats: &mut Chats, cx: &mut App, jid: &str, id: &str, change: impl FnOnce(&mut Data)) {
    let found = chats.list.iter().find(|c| c.jid == jid).and_then(|c| Some((c.thread, *c.ids.get(id)?)));
    if let Some((thread, record)) = found {
        thread.update(cx, |state, cx| {
            if let Some(i) = state.source.index_of(record) {
                mark(state, i, change);
            }
            cx.notify();
        });
    }
}

pub fn pin(chats: &mut Chats, cx: &mut App, jid: &str, id: &str, on: bool) {
    flag(chats, cx, jid, id, |d| d[PIN_AT] = u8::from(on));
}

pub fn status(chats: &mut Chats, cx: &mut App, jid: &str, id: &str, state: State) {
    flag(chats, cx, jid, id, |d| d[STATE_AT] = d[STATE_AT].max(state as u8));
}

pub fn rename(chats: &mut Chats, cx: &mut App, jid: &str, name: &str) {
    if let (Some(at), Some(sidebar)) = (chats.list.iter().position(|c| c.jid == jid), chats.sidebar) {
        let chat = &mut chats.list[at];
        chat.name = tidy(name);
        sidebar.update(cx, |state, cx| {
            sidebar::sync(state, at, &chat.name, &chat.last, &chat.avatar);
            cx.notify();
        });
    }
}

fn tidy(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn flags(chats: &mut Chats, cx: &mut App, jid: &str, unread: Option<u32>, archived: Option<bool>, pinned: Option<bool>) {
    if let Some(at) = chats.list.iter().position(|c| c.jid == jid) {
        let chat = &mut chats.list[at];
        chat.unread = unread.unwrap_or(chat.unread);
        chat.archived = archived.unwrap_or(chat.archived);
        if pinned.is_some_and(|p| p != chat.pinned) {
            chat.pinned = !chat.pinned;
            let to = place(chats, at);
            redraw(chats, cx, at.min(to), at.max(to));
        }
    }
}

pub fn bump(chats: &mut Chats, jid: &str) {
    if let Some(chat) = chats.list.iter_mut().find(|c| c.jid == jid) {
        chat.unread += 1;
    }
}

pub fn avatar(chats: &mut Chats, cx: &mut App, jid: &str, path: String) {
    if let (Some(at), Some(sidebar)) = (chats.list.iter().position(|c| c.jid == jid), chats.sidebar) {
        let chat = &mut chats.list[at];
        chat.avatar = path.into();
        sidebar.update(cx, |state, cx| {
            sidebar::sync(state, at, &chat.name, &chat.last, &chat.avatar);
            cx.notify();
        });
    }
}

pub fn wanted(chats: &mut Chats) -> Vec<String> {
    chats.list.iter_mut().filter_map(|c| (!std::mem::replace(&mut c.asked, true)).then(|| c.jid.clone())).collect()
}

pub fn older(chats: &mut Chats, cx: &mut App, jid: &str, rows: &[Row], loaded: usize) {
    if let Some(chat) = chats.list.iter_mut().find(|c| c.jid == jid) {
        let base = chat.thread.update(cx, |state, cx| {
            cx.notify();
            if state.source.len() == loaded { prepend(state, rows) } else { None }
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
            sidebar::sync(state, k, &name, &last, "");
            cx.notify();
        });
        chats.list.push(Chat { jid: format!("{k}@sample"), ids: HashMap::new(), name, last: last.into(), avatar: SharedString::default(), unread: 0, archived: false, pinned: false, asked: false, ts: 0, thread: new_thread(cx, Source::Sample(source)) });
    }
}
