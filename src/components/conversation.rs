use blenderui::prelude::*;

use crate::backend::event;
use blenderui::vlist::variable_list;

use crate::components::thread::{copy, select, Chats};
use crate::{theme, utils::{cx, initial}};

const ROUND: &str = "shrink-0 rounded-full flex items-center justify-center transition-[transform,background-color] duration-150 active:scale-95";

#[component]
pub fn Conversation(name: SharedString, chat: usize, inbox: Signal<Chats>) {
    let (thread, jid) = inbox.with(|c| c.list.get(chat).map(|c| (c.thread, c.jid.clone())).unzip());

    let draft = use_signal(String::new());
    let shift = use_signal(false);

    let ready = draft.with(|d| !d.trim().is_empty());

    let send = move || {
        let text = draft.get().trim().to_string();
        if text.is_empty() {
            return;
        }
        inbox.with(|c| c.list.get(chat).map(|c| event::send(&c.jid, &text)));
        draft.set(String::new());
    };

    let initial = initial(&name);

    rsx! {
        <div class="relative flex flex-col w-full h-full bg-[color:var(--wz-bg)] text-[color:var(--wz-fg)]" style={theme::vars()}>
            <header class="relative z-[2] flex items-center gap-3 px-4 py-3 bg-[color:var(--wz-surface)]">
                <span class="shrink-0 size-9 rounded-full flex items-center justify-center bg-[color:var(--wz-chip)] text-[15px] font-medium">{initial}</span>
                <div class="flex-1 min-w-0 flex flex-col">
                    <span class="text-[15px] leading-5 font-medium truncate">{name}</span>
                    <span class="text-xs leading-4 text-[color:var(--wz-muted)]">"online"</span>
                </div>
                <div class="shrink-0 flex gap-1 -mr-1.5">
                    <div class="group relative flex">
                        <div class={cx(&[ROUND, "size-8 cursor-pointer hover:bg-[color:var(--wz-chip)]"])} key="audio">
                            <img src="public/icons/phone.svg" width="16" height="16" />
                        </div>
                        <div class="absolute top-10 right-0 px-2.5 py-1.5 rounded-lg bg-[color:var(--wz-popover)] text-[color:var(--wz-fg)] text-xs leading-4 whitespace-nowrap z-[3] opacity-0 scale-[0.98] transition-[opacity,scale] duration-[50ms] ease-out group-hover:opacity-100 group-hover:scale-100 group-hover:duration-150 group-hover:delay-[80ms]">"Audio call"</div>
                    </div>
                </div>
            </header>
            <div class="h-px shrink-0 bg-[color:var(--wz-border)]" />

            <div class="flex-1 min-h-0">
                {match thread {
                    Some(thread) => rsx! { {variable_list(&thread).on_item_click(select).on_copy(copy).on_view_change(move |info| if let (0, Some(jid)) = (info.range.start, &jid) { event::older(jid, info.count) }).size_full()} },
                    None => rsx! { <div /> },
                }}
            </div>

            <div class="absolute bottom-0 left-0 right-[10px] flex items-end gap-2 px-4 pt-2 pb-4">
                <label class="flex-1 min-w-0 flex items-center min-h-10 px-3.5 rounded-[20px] bg-[color:var(--wz-surface)] text-[color:var(--wz-fg)] focus-within:bg-[color:var(--wz-chip)]">
                    <textarea class="flex-1 min-w-0 py-2.5 bg-transparent border-none outline-none resize-none text-sm leading-5 text-[color:var(--wz-fg)] field-sizing-content max-h-32" rows="1" live="true" placeholder="Type a message"
                              value={draft.get()}
                              onKeyDown={move |e| shift.set(e.keystroke.modifiers.shift)}
                              onInput={move |e| {
                                  let v = e.value.clone();
                                  // send on enter unless shift was held
                                  if v.ends_with('\n') && !shift.get() {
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
        </div>
    }
}
