use blenderui::prelude::*;

use super::row::{pill, LINE};
use crate::fonts::Phase;
use crate::hub::Hub;
use crate::icons::{act, PACKS};

#[component]
pub fn Choice(hub: Hub, at: usize) {
    let pack = &PACKS[at];
    let phase = hub.icons.with(|m| m.get(pack.id).copied().unwrap_or(Phase::Ready));
    let (label, live) = match (phase, hub.pack.get() == pack.id) {
        (Phase::Done, true) => ("In use", false),
        (Phase::Done, false) => ("Use", true),
        (Phase::Ready, _) => ("Download", true),
        (Phase::Loading, _) => ("Downloading", false),
        (Phase::Failed, _) => ("Retry", true),
    };

    rsx! {
        <div class={LINE} style="border-color:var(--wz-border)">
            <div class="min-w-0 flex flex-col">
                <span class="text-sm">{pack.name}</span>
                <span class="text-xs text-[color:var(--wz-muted)]">{pack.note}</span>
            </div>
            <div class={pill(live)} onClick={move |_, w, cx| if live { act(hub, cx, at); w.repaint(); }}>{label}</div>
        </div>
    }
}
