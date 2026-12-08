use blenderui::prelude::*;
use blenderui::vlist::{ItemSource, List, PaintSink, Rect, Rgba, VecSource};

use super::embed::clip;
use super::style::{Style, SMALL};
use crate::backend::card::{self, Card};
use crate::backend::event;
use crate::backend::kind::Kind;
use crate::utils;

pub const PART: u32 = u32::MAX - 7_000;
pub const MESSAGE: u32 = u32::MAX - 8_000;
pub const HEIGHT: f32 = REGION + ACTION;
pub const STAMP: f32 = ACTION + 6.0 + SMALL / 2.0;
const PAD: f32 = 12.0;
const AVATAR: f32 = 44.0;
const GAP: f32 = 12.0;
const ACTION: f32 = 40.0;
const REGION: f32 = PAD + AVATAR + PAD;

pub struct Contact {
    text: String,
    cards: Vec<Card>,
    title: String,
}

impl Contact {
    const fn direct(&self) -> Option<&Card> {
        match self.cards.as_slice() {
            [one] if one.jid.is_some() => Some(one),
            _ => None,
        }
    }
}

pub fn contact(kind: Kind, text: &str) -> Option<Contact> {
    let cards = card::split(text);
    (kind == Kind::Contact && !cards.is_empty()).then(|| Contact { text: text.to_owned(), title: card::title(&cards), cards })
}

pub fn body(kind: Kind, text: &str) -> &str {
    if kind == Kind::Contact { "" } else { text }
}

fn found(i: usize, list: &List<VecSource, Style>) -> Option<&Contact> {
    list.source.id_at(i).and_then(|id| list.style.contacts.get(&id))
}

pub fn hot(at: Rect, k: f32) -> [(Rect, u32); 2] {
    [(Rect::new(at.x, at.y, at.w, REGION * k), PART), (Rect::new(at.x, at.y + REGION * k, at.w, ACTION * k), MESSAGE)]
}

pub fn area(bubble: Rect, k: f32) -> Rect {
    Rect::new(bubble.x, bubble.y, bubble.w, HEIGHT * k)
}

fn centered(sink: &mut dyn PaintSink, (x, span): (f32, f32), y: f32, text: &str, size: f32, color: Rgba) {
    let width = sink.text_width(text, size);
    sink.text(x + (span - width) / 2.0, y, text, size, color);
}

pub fn draw(sink: &mut dyn PaintSink, at: Rect, contact: &Contact, k: f32, ink: Rgba, link: Rgba) {
    let avatar = Rect::new(at.x + PAD * k, at.y + PAD * k, AVATAR * k, AVATAR * k);
    let mid = avatar.y + avatar.h / 2.0;
    let letter = utils::initial(contact.cards.first().map_or("", |c| c.name.as_str()));
    sink.round(avatar, avatar.w / 2.0, ink.opacity(0.12));
    centered(sink, (avatar.x, avatar.w), mid, &letter, 20.0 * k, ink.opacity(0.6));
    let x = avatar.x + (AVATAR + GAP) * k;
    let title = clip(sink, &contact.title, 15.0 * k, at.x + at.w - x - PAD * k);
    sink.text(x, mid, &title, 15.0 * k, link);
    sink.round(Rect::new(at.x, at.y + REGION * k, at.w, k), 0.0, ink.opacity(0.12));
    let label = match (contact.direct(), contact.cards.len()) {
        (Some(_), _) => "Message",
        (_, 1) => "View QR",
        _ => "View all",
    };
    centered(sink, (at.x, at.w), at.y + (REGION + ACTION / 2.0) * k, label, 15.0 * k, link);
}

pub fn act(i: usize, list: &List<VecSource, Style>, shown: Signal<(String, usize)>, open: Signal<bool>) {
    match found(i, list).and_then(Contact::direct) {
        Some(Card { jid: Some(jid), name, .. }) => event::open(jid, name),
        _ => show(i, list, shown, open),
    }
}

pub fn show(i: usize, list: &List<VecSource, Style>, shown: Signal<(String, usize)>, open: Signal<bool>) {
    if let Some(contact) = found(i, list) {
        shown.set((contact.text.clone(), 0));
        open.set(true);
    }
}
