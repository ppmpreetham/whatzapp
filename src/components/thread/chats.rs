use std::collections::{BTreeMap, HashMap};

use blenderui::prelude::*;
use blenderui::vlist::{ItemSource, VecSource};

use super::image::arrived;
use super::mention::{self, Rank};
use super::reply::reached;
use super::sticker;
use super::style::plain;
use super::rows::{append, revised, shrink, Revision, balloted, mark, new_thread, prepend, reshaped, restyled, tallied, Thread};
use super::style::{Data, PIN_AT, STATE_AT};
use crate::backend::event;
use crate::backend::model::{Member, Row, State, EVERYONE, ME};
use crate::storage::avatars;
use crate::storage::messages::RECENT;
use crate::utils;
use crate::components::sidebar::{self, Card, Sidebar};

#[derive(Clone)]
pub struct Chat {
    pub jid: String,
    ids: HashMap<String, u64>,
    pub name: String,
    pub last: SharedString,
    pub by: String,
    pub avatar: SharedString,
    pub people: BTreeMap<String, String>,
    pub roster: Vec<Member>,
    pub unread: u32,
    pub archived: bool,
    pub pinned: bool,
    pub muted: bool,
    asked: bool,
    ts: u64,
    pub thread: Thread,
}

#[derive(Clone)]
pub struct Chats {
    pub list: Vec<Chat>,
    index: HashMap<String, usize>,
    pub sidebar: Option<Sidebar>,
    selected: Signal<usize>,
}

impl Chat {
    fn meet(&mut self, from: &str, by: &str) {
        if !from.is_empty() && !by.is_empty() {
            mention::learn(from, by, Rank::Push);
            if self.people.insert(from.into(), by.into()).is_none() && !mention::saved(from) {
                event::contacts();
            }
        }
    }

    #[must_use]
    pub fn card(&self) -> Card<'_> {
        Card { name: &self.name, last: &self.last, by: &self.by, avatar: &self.avatar, pinned: self.pinned, muted: self.muted, unread: self.unread, ts: self.ts }
    }
}

impl Chats {
    #[must_use]
    pub fn new(selected: Signal<usize>) -> Self {
        Self { list: Vec::new(), index: HashMap::new(), sidebar: None, selected }
    }

    #[must_use]
    pub fn jid(&self, at: usize) -> Option<String> {
        self.list.get(at).map(|c| c.jid.clone())
    }

    fn at(&self, jid: &str) -> Option<usize> {
        self.index.get(jid).copied()
    }

    fn get(&self, jid: &str) -> Option<&Chat> {
        self.list.get(self.at(jid)?)
    }

    fn get_mut(&mut self, jid: &str) -> Option<&mut Chat> {
        let at = self.at(jid)?;
        self.list.get_mut(at)
    }
}

fn ensure(chats: &mut Chats, cx: &mut App, jid: String) -> usize {
    chats.at(&jid).unwrap_or_else(|| {
        let name = utils::user(&jid).to_string();
        chats.index.insert(jid.as_str().into(), chats.list.len());
        chats.list.push(Chat { jid, ids: HashMap::new(), name, last: SharedString::default(), by: String::new(), avatar: SharedString::default(), people: BTreeMap::new(), roster: Vec::new(), unread: 0, archived: false, pinned: false, muted: false, asked: false, ts: 0, thread: new_thread(cx, VecSource::new()) });
        chats.list.len() - 1
    })
}

pub fn launch(chats: &mut Chats, cx: &mut App, jid: String, name: &str) -> usize {
    let fresh = chats.at(&jid).is_none();
    let at = ensure(chats, cx, jid);
    if fresh {
        chats.list[at].name = tidy(name);
        redraw(chats, cx, at, at);
    }
    at
}

pub fn push(chats: &mut Chats, cx: &mut App, jid: String, name: &str, row: Row) {
    if !row.id.is_empty() && chats.get(&jid).is_some_and(|c| c.ids.contains_key(&row.id)) {
        return;
    }
    let at = ensure(chats, cx, jid);
    let chat = &mut chats.list[at];
    chat.meet(&row.from, &row.by);
    if !name.is_empty() {
        chat.name = tidy(name);
        mention::learn(&chat.jid, &chat.name, Rank::Chat);
    }
    let fresh = row.ts >= chat.ts;
    if sticker::wanted(&row) {
        event::download(&chat.jid, &row.id);
    }
    if !row.from.is_empty() && avatars::want(&row.from) {
        event::avatars(vec![row.from.as_str().into()]);
    }
    chat.ts = chat.ts.max(row.ts);
    if let Some(p) = &row.poll {
        faces(&p.votes);
    }
    let (id, by, kind) = (row.id.clone(), String::from(row.by.as_str()), row.kind);
    let (record, text) = chat.thread.update(cx, |state, cx| {
        append(state, row);
        cx.notify();
        let last = state.source.len() - 1;
        (state.source.id_at(last), state.source.get(last).map(|m| plain(&m.text).to_string()))
    });
    if let (true, Some(text)) = (fresh, text) {
        chat.last = if text.is_empty() { kind.to_string() } else { text }.into();
        chat.by = by;
    }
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
    for k in at.min(to)..=at.max(to) {
        if let Some(slot) = chats.index.get_mut(&chats.list[k].jid) {
            *slot = k;
        }
    }
    let now = chats.selected.get();
    let kept = if now > at { now - 1 } else { now };
    chats.selected.set(if now == at { to } else if kept >= to { kept + 1 } else { kept });
    to
}

fn redraw(chats: &mut Chats, cx: &mut App, lo: usize, hi: usize) {
    let sidebar = *chats.sidebar.get_or_insert_with(|| sidebar::new(cx, chats.selected));
    sidebar.update(cx, |state, cx| {
        for (k, chat) in chats.list.iter().enumerate().take(hi + 1).skip(lo) {
            sidebar::sync(state, k, &chat.card());
        }
        cx.notify();
    });
}

fn flag(chats: &mut Chats, cx: &mut App, jid: &str, id: &str, change: impl FnOnce(&mut Data)) {
    let found = chats.get(jid).and_then(|c| Some((c.thread, *c.ids.get(id)?)));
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
    flag(chats, cx, jid, id, |d| d[STATE_AT] = State::from_repr(d[STATE_AT]).unwrap_or_default().advance(state) as u8);
}

pub fn rename(chats: &mut Chats, cx: &mut App, jid: &str, name: &str, saved: bool) {
    mention::learn(jid, name, if saved { Rank::Saved } else { Rank::Chat });
    if let (Some(at), Some(sidebar)) = (chats.at(jid), chats.sidebar) {
        let chat = &mut chats.list[at];
        chat.name = tidy(name);
        sidebar.update(cx, |state, cx| {
            sidebar::sync(state, at, &chat.card());
            cx.notify();
        });
    }
}

fn tidy(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn flags(chats: &mut Chats, cx: &mut App, jid: &str, unread: Option<u32>, archived: Option<bool>, pinned: Option<bool>, muted: Option<bool>) {
    if let Some(at) = chats.at(jid) {
        let chat = &mut chats.list[at];
        chat.unread = unread.unwrap_or(chat.unread);
        chat.archived = archived.unwrap_or(chat.archived);
        chat.muted = muted.unwrap_or(chat.muted);
        let moved = pinned.is_some_and(|p| p != chat.pinned);
        if moved {
            chat.pinned = !chat.pinned;
        }
        let to = if moved { place(chats, at) } else { at };
        redraw(chats, cx, at.min(to), at.max(to));
    }
}

pub fn bump(chats: &mut Chats, cx: &mut App, jid: &str) {
    if let Some(at) = chats.at(jid) {
        chats.list[at].unread += 1;
        redraw(chats, cx, at, at);
    }
}

pub fn arrive(chats: &mut Chats, cx: &mut App, jid: &str, id: &str, path: String) {
    let found = chats.get(jid).and_then(|c| Some((c.thread, *c.ids.get(id)?)));
    if let Some((thread, record)) = found {
        thread.update(cx, |state, cx| {
            arrived(state, record, path);
            cx.notify();
        });
    }
}

pub fn crew(chats: &mut Chats, jid: &str, roster: Vec<Member>, everyone: bool) {
    let Some(chat) = chats.get_mut(jid) else { return };
    for member in roster.iter().filter(|m| !m.me) {
        mention::learn(&member.jid, &member.name, Rank::Push);
        if !chat.people.contains_key(&member.jid) {
            chat.people.insert(member.jid.clone(), mention::name(&member.jid));
            if !mention::saved(&member.jid) {
                event::contacts();
            }
        }
    }
    chat.roster = roster;
    if everyone {
        chat.people.insert(EVERYONE.into(), EVERYONE.into());
    } else {
        chat.people.remove(EVERYONE);
    }
}

pub fn revise(chats: &mut Chats, cx: &mut App, jid: &str, id: &str, change: Revision) {
    let Some(chat) = chats.get_mut(jid) else { return };
    let Some(record) = chat.ids.get(id).copied() else { return };
    if matches!(change, Revision::Forget) {
        chat.ids.remove(id);
    }
    chat.thread.update(cx, |list, cx| {
        revised(list, record, change);
        cx.notify();
    });
}

fn faces(votes: &[Vec<String>]) {
    let wanted: Vec<String> = votes.iter().flatten().filter(|v| *v != ME && avatars::want(v)).map(|v| v.as_str().into()).collect();
    if !wanted.is_empty() {
        event::avatars(wanted);
    }
}

pub fn ballots(chats: &mut Chats, cx: &mut App, jid: &str, id: &str, votes: Vec<Vec<String>>) {
    faces(&votes);
    let found = chats.get(jid).and_then(|c| Some((c.thread, *c.ids.get(id)?)));
    if let Some((thread, record)) = found {
        thread.update(cx, |state, cx| {
            balloted(state, record, votes);
            cx.notify();
        });
    }
}

pub fn tally(chats: &mut Chats, cx: &mut App, jid: &str, id: &str, counts: Vec<(String, u32)>) {
    let found = chats.get(jid).and_then(|c| Some((c.thread, *c.ids.get(id)?)));
    if let Some((thread, record)) = found {
        thread.update(cx, |state, cx| {
            tallied(state, record, counts);
            cx.notify();
        });
    }
}

pub fn avatar(chats: &mut Chats, cx: &mut App, jid: &str, path: String) {
    for chat in &chats.list {
        chat.thread.update(cx, |_, cx| cx.notify());
    }
    if let (Some(at), Some(sidebar)) = (chats.at(jid), chats.sidebar) {
        let chat = &mut chats.list[at];
        chat.avatar = path.into();
        sidebar.update(cx, |state, cx| {
            sidebar::sync(state, at, &chat.card());
            cx.notify();
        });
    }
}

pub fn wanted(chats: &mut Chats) -> Vec<String> {
    chats.list.iter_mut().filter_map(|c| (!std::mem::replace(&mut c.asked, true)).then(|| c.jid.clone())).collect()
}

pub fn older(chats: &mut Chats, cx: &mut App, jid: &str, rows: &[Row], loaded: usize) {
    if let Some(chat) = chats.get_mut(jid) {
        let (base, pending) = chat.thread.update(cx, |state, cx| {
            cx.notify();
            let base = (state.source.len() == loaded).then(|| prepend(state, rows));
            (base, reached(state))
        });
        pending.into_iter().for_each(|(id, shown)| event::reach(&chat.jid, &id, shown));
        rows.iter().for_each(|r| chat.meet(&r.from, &r.by));
        if let Some(base) = base {
            chat.ids.extend(rows.iter().enumerate().filter(|(_, r)| !r.id.is_empty()).map(|(i, r)| (r.id.clone(), base + i as u64)));
        }
    }
}

pub fn trim(chats: &mut Chats, cx: &mut App, jid: &str) {
    if chats.at(jid) == Some(chats.selected.get()) {
        return;
    }
    if let Some(chat) = chats.get_mut(jid) {
        let first = chat.thread.update(cx, |state, cx| {
            cx.notify();
            shrink(state, RECENT as usize)
        });
        if let Some(first) = first {
            chat.ids.retain(|_, record| *record >= first);
        }
    }
}

#[must_use]
pub fn loaded(chats: &Chats, cx: &App, jid: &str) -> usize {
    chats.get(jid).map_or(0, |c| c.thread.read(cx).source.len())
}

pub fn rephrase(chats: &Chats, cx: &mut App) {
    for chat in &chats.list {
        chat.thread.update(cx, |state, cx| {
            reshaped(state);
            cx.notify();
        });
    }
}

pub fn restyle(chats: &mut Chats, cx: &mut App) {
    for chat in &chats.list {
        chat.thread.update(cx, |state, cx| {
            restyled(state);
            cx.notify();
        });
    }
    if !chats.list.is_empty() {
        redraw(chats, cx, 0, chats.list.len() - 1);
    }
}
