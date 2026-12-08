use blenderui::prelude::*;

use super::ROUND;
use crate::backend::event;
use crate::components::thread::{reach, Chats};
use crate::needle;
use crate::storage::messages;
use crate::utils::cx;

fn hits(chats: &Chats, chat: usize, query: &str) -> Vec<String> {
    chats.list.get(chat).map(|c| messages::hits(&c.jid, query)).unwrap_or_default()
}

#[derive(Clone, Copy)]
pub struct Find {
    pub open: Signal<bool>,
    hits: Signal<Vec<String>>,
    at: Signal<usize>,
}

impl Find {
    #[must_use]
    pub fn create() -> Self {
        Self { open: use_signal(false), hits: use_signal(Vec::new()), at: use_signal(0) }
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
        let (Some(id), Some((jid, thread))) = (self.hits.with(|h| h.get(to).cloned()), inbox.with(|c| c.list.get(chat).map(|c| (c.jid.clone(), c.thread)))) else { return };
        self.at.set(to);
        let pending = thread.update(cx, |state, cx| {
            cx.notify();
            reach(state, id)
        });
        pending.into_iter().for_each(|(id, shown)| event::reach(&jid, &id, shown));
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
