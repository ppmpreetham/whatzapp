use blenderui::prelude::*;
use blenderui::vlist::{ItemSource, List, VecSource};

use super::mention;
use super::style::Style;
use crate::backend::event;
use crate::backend::poll::Poll;

pub fn voters(i: usize, list: &List<VecSource, Style>, shown: Signal<Option<Poll>>) {
    shown.set(list.source.id_at(i).and_then(|id| list.style.polls.get(&id)).cloned());
}

pub fn answer(i: usize, option: usize, list: &List<VecSource, Style>, jid: &str) {
    let Some(record) = list.source.id_at(i) else { return };
    let (Some(poll), Some(id)) = (list.style.polls.get(&record), list.style.keys.get(&record)) else { return };
    let picked = poll.options.iter().enumerate().filter(|&(k, _)| if k == option { !poll.mine(k) } else { poll.mine(k) && poll.most != 1 }).map(|(_, name)| name.clone()).collect();
    event::vote(jid, id, picked);
}

#[component]
pub fn Ballot(poll: Poll, shown: Signal<Option<Poll>>) {
    let rows: Vec<(String, String, Vec<String>)> = poll
        .options
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let who: Vec<String> = poll.votes.get(i).into_iter().flatten().map(|v| mention::name(v)).collect();
            (name.clone(), who.len().to_string(), who)
        })
        .collect();

    rsx! {
        <div class="absolute inset-0 z-20 flex items-center justify-center bg-black/50" onClick={move |_, w, _| { shown.set(None); w.repaint(); }}>
            <div class="w-80 max-h-[80%] overflow-y-auto p-4 flex flex-col gap-3 rounded-xl border bg-[color:var(--wz-surface)]" style="border-color:var(--wz-border)" onClick={move |_, _, cx| cx.stop_propagation()}>
                {for (name, count, who) in rows {
                    <div class="flex flex-col gap-1">
                        <div class="flex justify-between gap-4 text-sm font-medium">
                            <span>{name}</span>
                            <span class="text-[color:var(--wz-muted)]">{count}</span>
                        </div>
                        {for v in who {
                            <span class="text-xs text-[color:var(--wz-muted)]">{v}</span>
                        }}
                    </div>
                }}
            </div>
        </div>
    }
}
