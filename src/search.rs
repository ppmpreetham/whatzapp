use blenderui::prelude::*;
use blenderui::vlist::ItemSource;
use nucleo::pattern::{CaseMatching, Normalization, Pattern};
use nucleo::{Config, Matcher, Utf32Str};

use crate::components::sidebar::{self, Sidebar};
use crate::components::thread::{older, reveal, Chats};
use crate::storage::messages;
use crate::tabs::Tab;

pub fn filter(chats: &Chats, cx: &mut App, selected: Signal<usize>, query: &str, tab: Tab, previous: Option<Sidebar>) -> Option<Sidebar> {
    let searching = !query.trim().is_empty();
    if !searching && tab == Tab::All && !chats.list.iter().any(|c| c.archived) {
        return None;
    }
    let pattern = Pattern::parse(query, CaseMatching::Smart, Normalization::Smart);
    let (mut matcher, mut buf) = (Matcher::new(Config::DEFAULT), Vec::new());
    let scores: Vec<Option<u32>> = chats.list.iter().map(|c| if searching { pattern.score(Utf32Str::new(&c.name, &mut buf), &mut matcher) } else { Some(0) }).collect();
    let floor = scores.iter().flatten().max().map_or(0, |best| best / 2);
    let offset = previous.map_or(0.0, |old| old.read(cx).view.scroll_extent().0);
    let found = sidebar::new(cx, selected);
    found.update(cx, |state, cx| {
        for (at, chat) in chats.list.iter().enumerate().filter(|(at, c)| tab.matches(c) && scores[*at].is_some_and(|s| s >= floor)) {
            sidebar::show(state, at, &chat.name, &chat.last, &chat.avatar);
        }
        state.view.scroll_to_offset(offset);
        cx.notify();
    });
    Some(found)
}

pub fn hits(chats: &Chats, chat: usize, query: &str) -> Vec<usize> {
    chats.list.get(chat).map(|c| messages::hits(&c.jid, query)).unwrap_or_default()
}

pub fn go(chats: &mut Chats, cx: &mut App, chat: usize, offset: usize) {
    if let Some((jid, thread)) = chats.list.get(chat).map(|c| (c.jid.clone(), c.thread)) {
        let loaded = thread.read(cx).source.len();
        if offset >= loaded {
            older(chats, cx, &jid, &messages::before(&jid, loaded, offset + 1 - loaded), loaded);
        }
        thread.update(cx, |state, cx| {
            let len = state.source.len();
            reveal(state, len.saturating_sub(offset + 1));
            cx.notify();
        });
    }
}

#[derive(Clone, Copy)]
pub struct Find {
    pub open: Signal<bool>,
    needle: Signal<String>,
    hits: Signal<Vec<usize>>,
    at: Signal<usize>,
}

impl Find {
    pub fn create() -> Self {
        Self { open: use_signal(false), needle: use_signal(String::new()), hits: use_signal(Vec::new()), at: use_signal(0) }
    }

    pub fn text(self) -> String {
        self.needle.get()
    }

    pub fn tally(self) -> String {
        let total = self.hits.with(Vec::len);
        match (total, self.needle.with(|n| n.trim().is_empty())) {
            (0, true) => String::new(),
            (0, false) => "0 / 0".into(),
            _ => format!("{} / {total}", self.at.get() + 1),
        }
    }

    pub fn clear(self) {
        self.needle.set(String::new());
        self.hits.set(Vec::new());
        self.at.set(0);
    }

    pub fn query(self, inbox: Signal<Chats>, chat: usize, text: &str, cx: &mut App) {
        if text != self.needle.get() {
            self.needle.set(text.into());
            self.hits.set(inbox.with(|c| hits(c, chat, text)));
            self.jump(inbox, chat, 0, cx);
        }
    }

    pub fn step(self, inbox: Signal<Chats>, chat: usize, back: bool, cx: &mut App) {
        let total = self.hits.with(Vec::len).max(1);
        self.jump(inbox, chat, if back { (self.at.get() + total - 1) % total } else { (self.at.get() + 1) % total }, cx);
    }

    fn jump(self, inbox: Signal<Chats>, chat: usize, to: usize, cx: &mut App) {
        if let Some(offset) = self.hits.with(|h| h.get(to).copied()) {
            self.at.set(to);
            inbox.update_untracked(|c| go(c, cx, chat, offset));
        }
    }
}
