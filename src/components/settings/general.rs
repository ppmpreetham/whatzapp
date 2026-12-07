use blenderui::prelude::*;

use super::sample::Sample;
use super::toggle::Toggle;
use crate::components::thread::restyle;
use crate::hub::Hub;
use crate::prefs::{self, Accept, Embed, ALL};

fn choose(hub: Hub, kind: Embed, cx: &mut blenderui::App) {
    prefs::set_embed(kind);
    hub.embed.set(kind);
    hub.inbox.update(|c| restyle(c, cx));
}

#[component]
pub fn General(hub: Hub) {
    let _ = hub.prefs.get();
    let unlocked = prefs::LINKS.get();

    rsx! {
        <div class="flex-1 min-h-0 overflow-y-auto px-6 pb-6">
            {for at in 0..ALL.len() {
                <Toggle hub={hub} at={at} />
            }}
            <div class={if unlocked { "flex items-center justify-between gap-4 py-3 border-b" } else { "flex items-center justify-between gap-4 py-3 border-b opacity-40" }} style="border-color:var(--wz-border)">
                <div class="min-w-0 flex flex-col">
                    <span class="text-sm">"Preview style"</span>
                    <span class="text-xs text-[color:var(--wz-muted)]">"Put the picture beside the title, or above it."</span>
                </div>
                <div class="shrink-0 flex gap-1">
                    {for (kind, name) in [(Embed::Side, "Side"), (Embed::Top, "Top")] {
                        <div class={if hub.embed.get() == kind { "h-8 px-3 rounded-md flex items-center text-sm cursor-pointer bg-[color:var(--wz-chip)]" } else { "h-8 px-3 rounded-md flex items-center text-sm cursor-pointer text-[color:var(--wz-muted)]" }} onClick={move |_, _, cx| if unlocked { choose(hub, kind, cx) }}>{name}</div>
                    }}
                </div>
            </div>
            <div class="flex items-center justify-between gap-4 py-3 border-b" style="border-color:var(--wz-border)">
                <div class="min-w-0 flex flex-col">
                    <span class="text-sm">"Accept suggestions with"</span>
                    <span class="text-xs text-[color:var(--wz-muted)]">"Which key completes an @mention or :emoji."</span>
                </div>
                <div class="shrink-0 flex gap-1">
                    {for kind in [Accept::Both, Accept::Tab, Accept::Enter] {
                        <div class={if prefs::accept() == kind { "h-8 px-3 rounded-md flex items-center text-sm cursor-pointer bg-[color:var(--wz-chip)]" } else { "h-8 px-3 rounded-md flex items-center text-sm cursor-pointer text-[color:var(--wz-muted)]" }} onClick={move |_, _, _| { prefs::set_accept(kind); hub.prefs.set(hub.prefs.get() + 1); }}>{<&str>::from(kind)}</div>
                    }}
                </div>
            </div>
            {match unlocked {
                true => rsx! { <Sample kind={hub.embed.get()} /> },
                false => rsx! { <div /> },
            }}
        </div>
    }
}
