use blenderui::prelude::*;
use nucleo::pattern::{CaseMatching, Normalization, Pattern};
use nucleo::{Config, Matcher, Utf32Str};

use crate::components::sidebar::{self, Sidebar};
use crate::components::thread::Chats;

pub fn filter(chats: &Chats, cx: &mut App, selected: Signal<usize>, query: &str) -> Option<Sidebar> {
    if query.trim().is_empty() {
        return None;
    }
    let pattern = Pattern::parse(query, CaseMatching::Smart, Normalization::Smart);
    let (mut matcher, mut buf) = (Matcher::new(Config::DEFAULT), Vec::new());
    let scores: Vec<Option<u32>> = chats.list.iter().map(|c| pattern.score(Utf32Str::new(&c.name, &mut buf), &mut matcher)).collect();
    let floor = scores.iter().flatten().max().map_or(0, |best| best / 2);
    let found = sidebar::new(cx, selected);
    found.update(cx, |state, cx| {
        for (at, chat) in chats.list.iter().enumerate().filter(|(at, _)| scores[*at].is_some_and(|s| s >= floor)) {
            sidebar::show(state, at, &chat.name, &chat.last, &chat.avatar);
        }
        cx.notify();
    });
    Some(found)
}
