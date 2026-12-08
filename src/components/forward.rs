use blenderui::prelude::*;

use super::dot::Dot;
use crate::backend::{card, event};
use crate::hub::Hub;
use crate::{theme, utils};

#[component]
fn Choice(picked: Signal<Vec<String>>, jid: String, name: String) {
    let target = jid.clone();
    let chosen = picked.with(|p| p.contains(&jid));

    rsx! {
        <div class={if chosen { "h-12 px-2 flex items-center gap-3 rounded-lg cursor-pointer bg-[color:var(--wz-chip)]" } else { "h-12 px-2 flex items-center gap-3 rounded-lg cursor-pointer hover:bg-[color:var(--wz-chip)]" }} onClick={move |_, w, _| {
            picked.update(|p| match p.iter().position(|j| *j == target) {
                Some(at) => {
                    p.remove(at);
                }
                None => p.push(target.clone()),
            });
            w.repaint();
        }}>
            <Dot jid={jid} size={32.0} style={String::new()} />
            <span class="flex-1 truncate text-sm">{name}</span>
            <span class={if chosen { "size-5 rounded-full flex items-center justify-center text-xs text-white bg-[color:var(--wz-accent)]" } else { "size-5 rounded-full border" }} style="border-color:var(--wz-border)">{if chosen { "\u{2713}" } else { "" }}</span>
        </div>
    }
}

#[component]
pub fn Forward(hub: Hub) {
    let query = use_signal(String::new());
    let picked = use_signal(Vec::<String>::new());
    let needle = query.get().to_lowercase();
    let sharing = hub.forward.get().is_some_and(|(_, id)| id.is_empty());
    let chats: Vec<(String, String)> = hub.inbox.with(|c| c.list.iter().filter(|c| c.name.to_lowercase().contains(&needle) && (!sharing || c.jid.ends_with("@s.whatsapp.net"))).map(|c| (c.jid.clone(), c.name.clone())).take(40).collect());
    let count = picked.with(Vec::len);

    rsx! {
        <div class="absolute inset-0 z-30 flex items-center justify-center" style={format!("background-color:rgba(0,0,0,0.55);{}", theme::vars())} onClick={move |_, w, _| { hub.forward.set(None); w.repaint(); }}>
            <div class="w-[360px] max-h-[80%] flex flex-col rounded-xl border overflow-hidden bg-[color:var(--wz-bg)] text-[color:var(--wz-fg)]" style="border-color:var(--wz-border)" onClick={move |_, _, cx| cx.stop_propagation()}>
                <div class="shrink-0 px-4 pt-4 pb-2 text-base font-semibold">{if sharing { "Share contact" } else { "Forward to" }}</div>
                <label class="shrink-0 mx-4 mb-2 flex items-center h-9 px-3.5 rounded-[18px] bg-[color:var(--wz-surface)]">
                    <textarea id="forward-search" autofocus="true" class="flex-1 min-w-0 bg-transparent border-none outline-none resize-none text-sm leading-5 text-[color:var(--wz-fg)]" rows="1" live="true" placeholder="Search chats" value={query.get()}
                              onInput={move |e| query.set(e.value.replace('\n', ""))} />
                </label>
                <div class="flex-1 min-h-0 overflow-y-auto px-2 pb-2">
                    {for (jid, name) in chats {
                        <Choice picked={picked} jid={jid} name={name} />
                    }}
                </div>
                <div class="shrink-0 p-3 flex items-center justify-between border-t" style="border-color:var(--wz-border)">
                    <span class="text-xs text-[color:var(--wz-muted)]">{format!("{count} selected")}</span>
                    <div class={if count > 0 { "h-9 px-4 rounded-full flex items-center text-sm cursor-pointer text-white bg-[color:var(--wz-accent)]" } else { "h-9 px-4 rounded-full flex items-center text-sm text-[color:var(--wz-muted)] bg-[color:var(--wz-chip)]" }} onClick={move |_, w, _| {
                        if let Some((chat, id)) = hub.forward.get() {
                            if id.is_empty() {
                                let (to, people): (Option<String>, Vec<String>) = hub.inbox.with(|c| (c.list.get(hub.selected.get()).map(|c| c.jid.clone()), c.list.iter().filter(|c| picked.with(|p| p.contains(&c.jid))).map(|c| card::build(&c.name, utils::user(&c.jid))).collect()));
                                to.iter().for_each(|to| event::share(to, &people));
                            } else {
                                picked.with(|p| p.iter().for_each(|to| event::forward(&chat, &id, to)));
                            }
                            hub.forward.set(None);
                        }
                        w.repaint();
                    }}>{if sharing { "Send" } else { "Forward" }}</div>
                </div>
            </div>
        </div>
    }
}
