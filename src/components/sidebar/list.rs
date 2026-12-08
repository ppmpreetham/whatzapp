use std::time::Instant;

use blenderui::prelude::*;
use blenderui::vlist::{Align, ItemSource, List, ListState, Message, Options, VecSource};

use super::rows::Rows;
use crate::storage::avatars;

const PREVIEW_CHARS: usize = 100;

pub type Sidebar = Entity<ListState<VecSource, Rows>>;

pub fn new(cx: &mut App, selected: Signal<usize>) -> Sidebar {
    let opts = Options { stick_to_bottom: false, ..Options::default() };
    let list = List::new(VecSource::new(), Rows::themed(selected), 384.0, 600.0, opts).expect("an empty list");
    cx.new(|cx| ListState::new(list, cx))
}

#[must_use]
pub fn neighbour(list: &List<VecSource, Rows>, chat: usize, back: bool) -> Option<usize> {
    let n = list.source.len();
    let next = match (list.source.index_of(chat as u64 + 1), back) {
        (Some(at), false) => (at + 1) % n,
        (Some(at), true) => (at + n - 1) % n,
        (None, false) => 0,
        (None, true) => n.saturating_sub(1),
    };
    self::chat(list, next)
}

pub fn reveal(list: &mut List<VecSource, Rows>, chat: usize) {
    let row = list.source.index_of(chat as u64 + 1);
    if let Some(row) = row.filter(|row| !list.view.visible_range().is_some_and(|seen| seen.contains(row))) {
        list.view.jump_to(row, Align::Center);
    }
}

pub fn hover(list: &mut List<VecSource, Rows>, item: Option<usize>) -> bool {
    let next = item.and_then(|i| list.source.get(i)).map(|m| m.id);
    let changed = next != list.style.hovered;
    if changed {
        list.style.left = list.style.hovered;
        list.style.from = list.style.row;
        list.style.row = item.filter(|_| next.is_some());
        list.style.hovered = next;
        list.style.since = Instant::now();
    }
    changed
}

#[must_use]
pub fn chat(list: &List<VecSource, Rows>, item: usize) -> Option<usize> {
    list.source.get(item).map(|m| m.id as usize - 1)
}

pub struct Card<'a> {
    pub name: &'a str,
    pub last: &'a str,
    pub by: &'a str,
    pub avatar: &'a str,
    pub pinned: bool,
    pub muted: bool,
    pub unread: u32,
    pub ts: u64,
}

fn row(card: &Card) -> Vec<u8> {
    let who = if crate::prefs::SENDER.get() && !card.by.is_empty() { format!("{}: ", card.by) } else { String::new() };
    let preview: String = who.chars().chain(card.last.lines().next().unwrap_or("").chars()).take(PREVIEW_CHARS).collect();
    let when = if card.ts == 0 { String::new() } else { crate::components::thread::label(card.ts, crate::backend::event::since_epoch().as_secs()) };
    format!("{preview}\0{}\0{}\0{}\0{}\0{when}", avatars::round(card.avatar), u8::from(card.pinned), card.unread, u8::from(card.muted)).into_bytes()
}

pub fn show(list: &mut List<VecSource, Rows>, at: usize, card: &Card) {
    list.source.push(Message { id: at as u64 + 1, text: card.name.into(), data: row(card), ..Message::default() });
    let _ = list.view.appended(1, card.name.len() as u64);
}

pub fn clear(list: &mut List<VecSource, Rows>) {
    let count = list.source.len();
    let bytes = list.source.drain_front(count);
    list.view.removed(0, count, bytes);
}

pub fn sync(list: &mut List<VecSource, Rows>, at: usize, card: &Card) {
    if at == list.source.len() {
        show(list, at, card);
    } else {
        if let Some(old) = list.source.get(at).filter(|m| m.text != card.name).map(|m| m.text.len() as u64) {
            list.source.set_text(at, card.name);
            list.view.edited(at, old, card.name.len() as u64);
        }
        list.source.set_data(at, &row(card));
    }
}
