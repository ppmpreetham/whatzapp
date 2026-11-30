use blenderui::prelude::*;

use super::attach::Attach;
use super::emoji::Emoji;
use super::picker::Pick;
use super::shortcode::{accept, Shortcode, Shortcodes};
use crate::backend::event;
use crate::components::thread::Chats;

#[component]
pub fn Composer(inbox: Signal<Chats>, chat: usize, shift: Signal<bool>, list: Shortcode) {
    let draft = use_signal(String::new());
    let ready = draft.with(|d| !d.trim().is_empty());

    let send = move || {
        let text = draft.get().trim().to_string();
        if text.is_empty() {
            return;
        }
        inbox.with(|c| c.list.get(chat).map(|c| event::send(&c.jid, &text)));
        draft.set(String::new());
    };

    rsx! {
        <div class="absolute bottom-0 left-0 right-[10px] flex items-end gap-2 px-4 pt-2 pb-4">
            <Shortcodes draft={draft} list={list} />
            <Emoji pick={Pick::Draft(draft, "composer")} right={false} />
            <Attach />
            <label class="flex-1 min-w-0 flex items-center min-h-10 px-3.5 rounded-[20px] bg-[color:var(--wz-surface)] text-[color:var(--wz-fg)] focus-within:bg-[color:var(--wz-chip)]">
                <textarea id="composer" class="flex-1 min-w-0 py-2.5 bg-transparent border-none outline-none resize-none text-sm leading-5 text-[color:var(--wz-fg)] field-sizing-content max-h-32" rows="1" live="true" placeholder="Type a message"
                          value={draft.get()}
                          onInput={move |e| {
                              list.at.set(0);
                              let v = e.value.replace('\t', "");
                              let entered = v.ends_with('\n') && !shift.get();
                              if let Some(done) = (entered || e.value.contains('\t')).then(|| accept(v.trim_end(), list.at.get())).flatten() {
                                  draft.set(done);
                              } else if entered {
                                  draft.set(v.trim_end().to_string());
                                  send();
                              } else {
                                  draft.set(v);
                              }
                          }} />
            </label>
            <div class={if ready { "shrink-0 size-10 rounded-[20px] flex items-center justify-center transition-[transform,background-color] duration-150 active:scale-95 cursor-pointer bg-[color:var(--wz-accent)]" } else { "shrink-0 size-10 rounded-[20px] flex items-center justify-center transition-[transform,background-color] duration-150 active:scale-95 cursor-default bg-[color:var(--wz-chip)]" }} onClick={move || send()}>
                <img src={if ready { "public/icons/send-ready.svg" } else { "public/icons/send.svg" }} width="16" height="16" />
            </div>
        </div>
    }
}
