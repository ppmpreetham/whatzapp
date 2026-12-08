use blenderui::prelude::*;
use blenderui::vlist::ItemSource;

use super::ROUND;
use crate::backend::event;
use crate::components::thread::{reveal, Chats};
use crate::needle;
use crate::storage::messages;
use crate::utils::cx;

fn hits(chats: &Chats, chat: usize, query: &str) -> Vec<usize> {
    chats.list.get(chat).map(|c| messages::hits(&c.jid, query)).unwrap_or_default()
}

fn go(find: Find, chats: &mut Chats, cx: &mut App, chat: usize, offset: usize) {
    if let Some((jid, thread)) = chats.list.get(chat).map(|c| (c.jid.clone(), c.thread)) {
        let loaded = thread.read(cx).source.len();
        if offset >= loaded {
            find.goal.set(Some(offset));
            return event::before(&jid, loaded, offset + 1 - loaded);
        }
        find.goal.set(None);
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
    hits: Signal<Vec<usize>>,
    at: Signal<usize>,
    goal: Signal<Option<usize>>,
}

impl Find {
    #[must_use]
    pub fn create() -> Self {
        Self { open: use_signal(false), hits: use_signal(Vec::new()), at: use_signal(0), goal: use_signal(None) }
    }

    #[must_use]
    pub fn text(self) -> String {
        needle::get()
    }

    pub fn tally(self) -> String {
        let total = self.hits.with(Vec::len);
        match (total, needle::get().trim().is_empty()) {
            (0, true) => String::new(),
            (0, false) => "0 / 0".into(),
            _ => format!("{} / {total}", self.at.get() + 1),
        }
    }

    pub fn clear(self) {
        needle::set("");
        self.hits.set(Vec::new());
        self.at.set(0);
        self.goal.set(None);
    }

    pub fn query(self, inbox: Signal<Chats>, chat: usize, text: &str, cx: &mut App) {
        if text != needle::get() {
            needle::set(text);
            self.hits.set(inbox.with(|c| hits(c, chat, text)));
            self.jump(inbox, chat, 0, cx);
            if let Some(thread) = inbox.with(|c| c.list.get(chat).map(|c| c.thread)) {
                thread.update(cx, |_, cx| cx.notify());
            }
        }
    }

    pub fn step(self, inbox: Signal<Chats>, chat: usize, back: bool, cx: &mut App) {
        let total = self.hits.with(Vec::len).max(1);
        self.jump(inbox, chat, if back { (self.at.get() + total - 1) % total } else { (self.at.get() + 1) % total }, cx);
    }

    fn jump(self, inbox: Signal<Chats>, chat: usize, to: usize, cx: &mut App) {
        if let Some(offset) = self.hits.with(|h| h.get(to).copied()) {
            self.at.set(to);
            inbox.update_untracked(|c| go(self, c, cx, chat, offset));
        }
    }

    pub fn arrive(self, inbox: Signal<Chats>, chat: usize, cx: &mut App) {
        if let Some(offset) = self.goal.get() {
            inbox.update_untracked(|c| go(self, c, cx, chat, offset));
        }
    }
}

#[component]
pub fn FindBar(find: Find, inbox: Signal<Chats>, chat: usize) {
    rsx! {
        <div class={if find.open.get() { "shrink-0 px-4 py-2 flex items-center gap-2" } else { "h-0 overflow-hidden" }}>
            <label class="flex-1 min-w-0 flex items-center h-9 px-3.5 rounded-[18px] bg-[color:var(--wz-surface)] focus-within:bg-[color:var(--wz-chip)]">
                <textarea id="find" class="flex-1 min-w-0 bg-transparent border-none outline-none resize-none text-sm leading-5 text-[color:var(--wz-fg)]" rows="1" live="true" placeholder="Search in chat" value={find.text()}
                          onInput={move |e, _, app| find.query(inbox, chat, &e.value.replace('\n', ""), app)} />
            </label>
            <span class="shrink-0 text-xs text-[color:var(--wz-muted)]">{find.tally()}</span>
            <div class={cx(&[ROUND, "size-8 cursor-pointer hover:bg-[color:var(--wz-chip)]"])} onClick={move |_, _, app| find.step(inbox, chat, true, app)}>
                <img src="public/icons/up.svg" width="16" height="16" />
            </div>
            <div class={cx(&[ROUND, "size-8 cursor-pointer hover:bg-[color:var(--wz-chip)]"])} onClick={move |_, _, app| find.step(inbox, chat, false, app)}>
                <img src="public/icons/down.svg" width="16" height="16" />
            </div>
        </div>
    }
}
