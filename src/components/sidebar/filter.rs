use std::cmp::Reverse;

use blenderui::prelude::*;
use nucleo::pattern::{CaseMatching, Normalization, Pattern};
use nucleo::{Config, Matcher, Utf32Str};

use super::list::{new, show};
use super::tabs::Tab;
use super::Sidebar;
use crate::components::plain::clear;
use crate::components::thread::Chats;
use crate::utils;

pub fn filter(chats: &Chats, cx: &mut App, selected: Signal<usize>, query: &str, tab: Tab, reuse: Option<Sidebar>, keep: bool) -> Option<Sidebar> {
    let searching = !query.trim().is_empty();
    if !searching && tab == Tab::All && !chats.list.iter().any(|c| c.archived() || c.locked()) {
        return None;
    }
    let pattern = Pattern::parse(query, CaseMatching::Smart, Normalization::Smart);
    let (mut matcher, mut buf) = (Matcher::new(Config::DEFAULT), Vec::new());
    let scores: Vec<Option<u32>> = chats.list.iter().map(|c| if searching { [c.name.as_str(), utils::user(&c.jid), c.by.as_str()].into_iter().filter_map(|n| pattern.score(Utf32Str::new(n, &mut buf), &mut matcher)).max() } else { Some(0) }).collect();
    let floor = scores.iter().flatten().max().map_or(0, |best| best / 2);
    let offset = reuse.filter(|_| keep).map_or(0.0, |old| old.read(cx).view.scroll_extent().0);
    let found = reuse.unwrap_or_else(|| new(cx, selected));
    found.update(cx, |state, cx| {
        clear(state);
        let mut order: Vec<usize> = (0..chats.list.len()).filter(|&at| tab.matches(chats, &chats.list[at]) && scores[at].is_some_and(|s| s >= floor)).collect();
        order.sort_by_key(|&at| Reverse(scores[at]));
        for at in order {
            show(state, at, &chats.list[at].card());
        }
        state.view.scroll_to_offset(offset);
        cx.notify();
    });
    Some(found)
}
