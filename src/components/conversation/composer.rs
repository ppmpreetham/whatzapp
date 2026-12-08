use blenderui::prelude::*;

use super::attach::Attach;
use super::emoji::Emoji;
use super::picker::Pick;
use super::chips::Chips;
use super::shortcode::{commit, crowd, dress, hop, open, tagged, Shortcode, Shortcodes};
use crate::backend::event;
use crate::backend::quote::Quote;
use crate::components::thread::name;
use crate::components::thread::Chats;
use crate::prefs;

#[component]
pub fn Composer(inbox: Signal<Chats>, chat: usize, shift: Signal<bool>, list: Shortcode, reply: Signal<Option<Quote>>, edit: Signal<Option<(String, String)>>, forward: Signal<Option<(String, String)>>, poll: Signal<bool>) {
    let draft = use_signal(String::new());
    let ready = draft.with(|d| !d.trim().is_empty());

    let send = move || {
        let text = draft.get().trim().to_string();
        if text.is_empty() {
            return;
        }
        let (text, mentions) = crowd(inbox, chat, |who| tagged(&text, who));
        inbox.with(|c| c.list.get(chat).map(|c| match edit.update_untracked(Option::take) {
            Some((id, _)) => event::edit(&c.jid, &id, &text),
            None => event::send(&c.jid, &text, reply.update_untracked(Option::take), mentions),
        }));
        draft.set(String::new());
    };

    use_effect!(move || { reply.set(None); edit.set(None); }, [chat]);
    use_effect!(move || if let Some((_, text)) = edit.get() { draft.set(text) }, [edit.get()]);
    let quoted = edit.with(|e| e.as_ref().map(|(_, text)| ("Edit message".to_string(), text.clone()))).or_else(|| reply.with(|r| r.as_ref().map(|q| (name(&q.from), q.line()))));

    rsx! {
        <div class="absolute bottom-0 left-0 right-[10px] flex flex-col px-4 pt-2 pb-4">
            {match quoted {
                Some((who, line)) => rsx! {
                    <div class="flex items-center gap-2 mb-2 pl-3.5 pr-1 py-1.5 rounded-xl bg-[color:var(--wz-surface)]">
                        <div class="flex-1 min-w-0 flex flex-col">
                            <span class="truncate text-xs font-bold text-[color:var(--wz-accent)]">{who}</span>
                            <span class="truncate text-sm text-[color:var(--wz-muted)]">{line}</span>
                        </div>
                        <div class="shrink-0 size-8 rounded-full flex items-center justify-center cursor-pointer hover:bg-[color:var(--wz-chip)]" onClick={move |_, w, _| { if edit.with(Option::is_some) { draft.set(String::new()); } edit.set(None); reply.set(None); w.repaint(); }}><img src="public/icons/close.svg" width="16" height="16" /></div>
                    </div>
                },
                None => rsx! { <div /> },
            }}
            <div class="flex items-end gap-2">
            <Shortcodes draft={draft} list={list} inbox={inbox} chat={chat} />
            <Emoji pick={Pick::Draft(draft, "composer")} right={false} />
            <Attach poll={poll} forward={forward} />
            <label class="relative flex-1 min-w-0 flex items-center min-h-10 px-3.5 rounded-[20px] bg-[color:var(--wz-surface)] text-[color:var(--wz-fg)] focus-within:bg-[color:var(--wz-chip)]">
                <Chips draft={draft} marks={list.marks} />
                <textarea id="composer" class="flex-1 min-w-0 py-2.5 bg-transparent border-none outline-none resize-none text-sm leading-5 text-[color:var(--wz-fg)] field-sizing-content max-h-32" rows="1" live="true" placeholder="Type a message"
                          value={draft.get()}
                          onKeyDown={move |e, w, cx| {
                              if !e.keystroke.modifiers.shift && crowd(inbox, chat, |who| hop(w, draft, who, &e.keystroke.key)) {
                                  cx.prevent_default();
                                  cx.stop_propagation();
                                  return;
                              }
                              if !e.keystroke.modifiers.control && e.keystroke.key.to_ascii_lowercase().ends_with("tab") && prefs::accept().tab() && crowd(inbox, chat, |who| draft.with(|d| open(d, who)) && commit(w, draft, list, list.at.get(), who, draft.with(String::len))) {
                                  cx.prevent_default();
                                  cx.stop_propagation();
                              }
                          }}
                          onInput={move |e, w, _| {
                              let v = e.value.replace('\t', "");
                              let entered = v.ends_with('\n') && !shift.get();
                              let picked = (entered && prefs::accept().enter()) || (e.value.contains('\t') && prefs::accept().tab());
                              if picked && crowd(inbox, chat, |who| commit(w, draft, list, list.at.get(), who, e.value.len())) {
                                  list.at.set(0);
                              } else if entered {
                                  draft.set(v.trim_end().to_string());
                                  send();
                              } else {
                                  list.at.set(0);
                                  draft.set(v);
                              }
                              list.marks.set(crowd(inbox, chat, |who| draft.with(|d| dress(w, d, who))));
                          }} />
            </label>
            <div class={if ready { "shrink-0 size-10 rounded-[20px] flex items-center justify-center transition-[transform,background-color] duration-150 active:scale-95 cursor-pointer bg-[color:var(--wz-accent)]" } else { "shrink-0 size-10 rounded-[20px] flex items-center justify-center transition-[transform,background-color] duration-150 active:scale-95 cursor-default bg-[color:var(--wz-chip)]" }} onClick={move || send()}>
                <img src={if ready { "public/icons/send-ready.svg" } else { "public/icons/send.svg" }} width="16" height="16" />
            </div>
            </div>
        </div>
    }
}
