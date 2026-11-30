use blenderui::prelude::*;
use nucleo::pattern::{CaseMatching, Normalization, Pattern};
use nucleo::{Config, Matcher, Utf32Str};

use super::list::{new, show};
use super::tabs::Tab;
use super::Sidebar;
use crate::components::thread::Chats;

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
    let found = new(cx, selected);
    found.update(cx, |state, cx| {
        for (at, chat) in chats.list.iter().enumerate().filter(|(at, c)| tab.matches(c) && scores[*at].is_some_and(|s| s >= floor)) {
            show(state, at, &chat.name, &chat.last, &chat.avatar, chat.pinned);
        }
        state.view.scroll_to_offset(offset);
        cx.notify();
    });
    Some(found)
}
