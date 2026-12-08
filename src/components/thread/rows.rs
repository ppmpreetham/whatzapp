use blenderui::prelude::*;
use blenderui::vlist::{ItemSource, List, ListState, ListView, Message, Options, VecSource, FLAG_HEADER};

use super::audio::audio;
use super::contact::{body, contact};
use super::document::document;
use super::embed::embed;
use super::format;
use super::reply::reply;
use super::image::picture;
use super::{mention, person};
use super::person::Person;
use super::style::{now_ms, spaced, Data, Style, BASE, BORN_AT, LAST_AT, EDIT_AT, MINE, PIN_AT, STATE_AT, TAIL_AT, TS_AT};
use crate::backend::model::{Row, State, DELETED};
use crate::storage::messages::RECENT;

pub type Thread = Entity<ListState<VecSource, Style>>;

pub(super) fn new_thread(cx: &mut App, source: VecSource) -> Thread {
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

pub enum Revision {
    Edit(String),
    Revoke,
    Forget,
}

fn shaped(style: &mut Style, id: u64, raw: &str, (mine, poll, edited): (bool, bool, bool)) -> String {
    let (text, tags) = mention::resolve(raw);
    let marks = format::marked(&text, &tags);
    if tags.is_empty() {
        style.raws.remove(&id);
    } else {
        style.raws.insert(id, raw.into());
    }
    if marks.is_empty() {
        style.marks.remove(&id);
    } else {
        style.marks.insert(id, marks);
    }
    if poll { text } else { spaced(&text, mine, edited) }
}

pub(super) fn revised(list: &mut List<VecSource, Style>, record: u64, change: Revision) {
    let List { source: v, view, style, .. } = list;
    let Some((i, old)) = v.index_of(record).and_then(|i| Some((i, v.get(i)?))) else { return };
    let (mine, bytes) = (old.sender == MINE, old.text.len() as u64);
    let revoked = matches!(change, Revision::Revoke);
    let text = match change {
        Revision::Forget => {
            v.remove(i);
            view.removed(i, 1, bytes);
            return;
        }
        Revision::Edit(text) => text,
        Revision::Revoke => {
            style.strip(record);
            DELETED.into()
        }
    };
    let text = shaped(style, record, &text, (mine, false, !revoked));
    let mut d = Data::try_from(v.get(i).map_or(&[][..], |m| m.data.as_slice())).unwrap_or_default();
    d[EDIT_AT] = u8::from(!revoked);
    v.set_data(i, &d);
    v.set_text(i, &text);
    view.edited(i, bytes, text.len() as u64);
}

pub(super) fn reshaped(list: &mut List<VecSource, Style>) {
    let List { source: v, view, style, .. } = list;
    let ids: Vec<u64> = style.raws.keys().copied().collect();
    for id in ids {
        let Some((i, old)) = v.index_of(id).and_then(|i| Some((i, v.get(i)?))) else { continue };
        let (mine, bytes, edited) = (old.sender == MINE, old.text.len() as u64, old.data.get(EDIT_AT).is_some_and(|b| *b != 0));
        let Some(raw) = style.raws.remove(&id) else { continue };
        let text = shaped(style, id, &raw, (mine, style.polls.contains_key(&id), edited));
        v.set_text(i, &text);
        view.edited(i, bytes, text.len() as u64);
    }
}

pub(super) fn sending(list: &List<VecSource, Style>) -> bool {
    let n = list.source.len();
    (n.saturating_sub(RECENT as usize)..n).any(|i| list.source.get(i).is_some_and(|m| m.data.get(STATE_AT) == Some(&(State::Sending as u8))))
}

pub(super) fn wipe(list: &mut List<VecSource, Style>) {
    let List { source: v, view, style, .. } = list;
    let count = v.len();
    let bytes = v.drain_front(count);
    view.removed(0, count, bytes);
    style.retain(u64::MAX);
}

pub(super) fn shrink(list: &mut List<VecSource, Style>, keep: usize) -> Option<u64> {
    let List { source: v, view, style, .. } = list;
    let cut = v.len().checked_sub(keep).filter(|cut| *cut > 0)?;
    let first = v.get(cut)?.id;
    let bytes = v.drain_front(cut);
    view.removed(0, cut, bytes);
    style.retain(first);
    Some(first)
}

pub(super) fn append(list: &mut List<VecSource, Style>, row: Row) {
    let List { source: v, view, style, .. } = list;
    let n = v.len();
    mention::learn(&row.from, &row.by, mention::Rank::Push);
    let (mine, is_poll) = (row.mine, row.poll.is_some());
    let sender = person::run(mine, &row.by);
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
    d[BORN_AT..TS_AT].copy_from_slice(&now_ms().to_le_bytes());
    d[TS_AT..EDIT_AT].copy_from_slice(&(row.ts as u32).to_le_bytes());
    d[EDIT_AT] = u8::from(row.edited);
    let id = v.get(n.wrapping_sub(1)).map_or(BASE, |m| m.id + 1);
    style.pictures.extend(picture(row.media.as_ref(), &row.id, row.kind).map(|p| (id, p)));
    style.embeds.extend(embed(row.link.as_ref()).map(|e| (id, e)));
    style.documents.extend(document(row.media.as_ref(), row.kind).map(|d| (id, d)));
    style.audios.extend(audio(row.media.as_ref(), row.kind).map(|a| (id, a)));
    style.replies.extend(reply(row.quote.as_ref()).map(|r| (id, r)));
    style.polls.extend(row.poll.map(|o| (id, o)));
    style.contacts.extend(contact(row.kind, &row.text).map(|c| (id, c)));
    style.reactions.insert(id, row.reactions);
    style.keys.insert(id, row.id);
    if sender > MINE {
        style.names.insert(id, Person { name: row.by, from: row.from });
    }
    let text = shaped(style, id, body(row.kind, &row.text), (mine, is_poll, row.edited));
    let bytes = text.len() as u64;
    v.push(Message { id, sender, flags: if first { FLAG_HEADER } else { 0 }, text, data: d.to_vec(), ..Message::default() });
    let _ = view.appended(1, bytes);
}

pub(super) fn prepend(list: &mut List<VecSource, Style>, rows: &[Row]) -> u64 {
    let List { source: v, view, style, .. } = list;
    let base = v.get(0).map_or(BASE, |m| m.id) - rows.len() as u64;
    let sender = |i: usize| rows.get(i).map(|r| person::run(r.mine, &r.by)).or_else(|| v.get(0).filter(|_| i == rows.len()).map(|m| m.sender));
    let messages: Vec<Message> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            mention::learn(&row.from, &row.by, mention::Rank::Push);
            let text = shaped(style, base + i as u64, body(row.kind, &row.text), (row.mine, row.poll.is_some(), row.edited));
            let mut d = Data::default();
            d[TAIL_AT] = u8::from(sender(i + 1) != sender(i));
            d[PIN_AT] = u8::from(row.pin);
            d[STATE_AT] = row.state as u8;
            d[TS_AT..EDIT_AT].copy_from_slice(&(row.ts as u32).to_le_bytes());
            d[EDIT_AT] = u8::from(row.edited);
            let head = i.checked_sub(1).and_then(sender) != sender(i);
            Message { id: base + i as u64, sender: person::run(row.mine, &row.by), flags: if head { FLAG_HEADER } else { 0 }, text, data: d.to_vec(), ..Message::default() }
        })
        .collect();
    style.keys.extend(rows.iter().enumerate().map(|(i, row)| (base + i as u64, row.id.clone())));
    style.names.extend(rows.iter().enumerate().filter(|(_, row)| !row.mine && !row.by.is_empty()).map(|(i, row)| (base + i as u64, Person { name: row.by.clone(), from: row.from.clone() })));
    style.reactions.extend(rows.iter().enumerate().map(|(i, row)| (base + i as u64, row.reactions.clone())));
    style.pictures.extend(rows.iter().enumerate().filter_map(|(i, row)| Some((base + i as u64, picture(row.media.as_ref(), &row.id, row.kind)?))));
    style.embeds.extend(rows.iter().enumerate().filter_map(|(i, row)| Some((base + i as u64, embed(row.link.as_ref())?))));
    style.documents.extend(rows.iter().enumerate().filter_map(|(i, row)| Some((base + i as u64, document(row.media.as_ref(), row.kind)?))));
    style.audios.extend(rows.iter().enumerate().filter_map(|(i, row)| Some((base + i as u64, audio(row.media.as_ref(), row.kind)?))));
    style.replies.extend(rows.iter().enumerate().filter_map(|(i, row)| Some((base + i as u64, reply(row.quote.as_ref())?))));
    style.polls.extend(rows.iter().enumerate().filter_map(|(i, row)| Some((base + i as u64, row.poll.clone()?))));
    style.contacts.extend(rows.iter().enumerate().filter_map(|(i, row)| Some((base + i as u64, contact(row.kind, &row.text)?))));
    let bytes = messages.iter().map(|m| m.text.len() as u64).sum();
    v.prepend(messages);
    let _ = view.prepended(rows.len(), bytes);
    base
}

pub(super) fn balloted(list: &mut List<VecSource, Style>, record: u64, votes: Vec<Vec<String>>) {
    if let Some(p) = list.style.polls.get_mut(&record) {
        p.votes = votes;
    }
}

pub(super) fn tallied(list: &mut List<VecSource, Style>, record: u64, counts: Vec<(String, u32)>) {
    let List { source, view, style, .. } = list;
    if let Some(i) = source.index_of(record) {
        style.reactions.insert(record, counts);
        let bytes = source.get(i).map_or(0, |m| m.text.len() as u64);
        view.edited(i, bytes, bytes);
    }
}

pub(super) fn restyled(list: &mut List<VecSource, Style>) {
    let List { source, view, style, .. } = list;
    for &record in style.embeds.keys().chain(style.names.keys()) {
        if let Some(i) = source.index_of(record) {
            let bytes = source.get(i).map_or(0, |m| m.text.len() as u64);
            view.edited(i, bytes, bytes);
        }
    }
}

pub(super) fn mark(list: &mut List<VecSource, Style>, i: usize, change: impl FnOnce(&mut Data)) {
    let List { source, view, .. } = list;
    tweak(source, view, i, change);
}
