use blenderui::prelude::*;

use crate::components::modal::modal;
use blenderui::vlist::{ItemSource, List, VecSource};

use super::mention;
use crate::components::dot::Dot;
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

type Tally = (String, usize, usize, Vec<(String, String)>);

#[component]
pub fn Ballot(poll: Poll, shown: Signal<Option<Poll>>) {
    let total: usize = poll.votes.iter().map(Vec::len).sum();
    let rows: Vec<Tally> = poll
        .options
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let who: Vec<(String, String)> = poll.votes.get(i).into_iter().flatten().map(|v| (v.clone(), mention::name(v))).collect();
            (name.clone(), who.len(), (who.len() * 100).checked_div(total).unwrap_or(0), who)
        })
        .collect();

    rsx! {
        {modal(move || shown.set(None), "w-[360px]", rsx! {
                <div class="shrink-0 px-5 pt-5 pb-3 flex items-baseline justify-between">
                    <span class="text-base font-semibold">"Votes"</span>
                    <span class="text-xs text-[color:var(--wz-muted)]">{format!("{total} vote{}", if total == 1 { "" } else { "s" })}</span>
                </div>
                <div class="flex-1 min-h-0 overflow-y-auto px-5 pb-5 flex flex-col gap-5">
                    {for (name, count, pct, who) in rows {
                        <div class="flex flex-col gap-2">
                            <div class="flex items-baseline justify-between gap-4">
                                <span class="text-sm font-medium">{name}</span>
                                <span class="shrink-0 text-xs tabular-nums text-[color:var(--wz-muted)]">{format!("{count} \u{00B7} {pct}%")}</span>
                            </div>
                            <div class="h-1 rounded-full bg-[color:var(--wz-chip)]"><div class="h-1 rounded-full bg-[color:var(--wz-accent)]" style={format!("width:{pct}%")} /></div>
                            {for (jid, voter) in who {
                                <div class="flex items-center gap-3 h-8">
                                    <Dot jid={jid} size={24.0} style={String::new()} />
                                    <span class="truncate text-sm">{voter}</span>
                                </div>
                            }}
                        </div>
                    }}
                </div>
        })}
    }
}
