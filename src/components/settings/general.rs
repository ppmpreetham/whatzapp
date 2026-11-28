use blenderui::prelude::*;

use crate::components::thread::restyle;
use crate::hub::Hub;
use crate::prefs::{self, Embed};

fn choose(hub: Hub, kind: Embed, cx: &mut blenderui::App) {
    prefs::set_embed(kind);
    hub.embed.set(kind);
    hub.inbox.update(|c| restyle(c, cx));
}

#[component]
pub fn General(hub: Hub) {
    let on = hub.marks.get();

    rsx! {
        <div class="flex-1 min-h-0 overflow-y-auto px-6 pb-6">
            <div class="flex items-center justify-between gap-4 py-3 border-b" style="border-color:var(--wz-border)">
                <div class="min-w-0 flex flex-col">
                    <span class="text-sm">"Show formatting marks"</span>
                    <span class="text-xs text-[color:var(--wz-muted)]">"Keep the *, _, ~ and ` characters visible around styled text."</span>
                </div>
                <div class={if on { "shrink-0 w-9 h-5 rounded-[10px] flex items-center cursor-pointer bg-[color:var(--wz-accent)]" } else { "shrink-0 w-9 h-5 rounded-[10px] flex items-center cursor-pointer bg-[color:var(--wz-chip)]" }}
                     onClick={move |_, w, _| { prefs::set_marks(!on); hub.marks.set(!on); w.repaint(); }}>
                    <div class={if on { "size-4 rounded-[8px] ml-[18px] bg-white" } else { "size-4 rounded-[8px] ml-0.5 bg-white" }} />
                </div>
            </div>
            <div class="flex items-center justify-between gap-4 py-3 border-b" style="border-color:var(--wz-border)">
                <div class="min-w-0 flex flex-col">
                    <span class="text-sm">"Link previews"</span>
                    <span class="text-xs text-[color:var(--wz-muted)]">"Show a link's title and picture beside it or above it."</span>
                </div>
                <div class="shrink-0 flex gap-1">
                    {for (kind, name) in [(Embed::Side, "Side"), (Embed::Top, "Top")] {
                        <div class={if hub.embed.get() == kind { "h-8 px-3 rounded-md flex items-center text-sm cursor-pointer bg-[color:var(--wz-chip)]" } else { "h-8 px-3 rounded-md flex items-center text-sm cursor-pointer text-[color:var(--wz-muted)]" }} onClick={move |_, _, cx| choose(hub, kind, cx)}>{name}</div>
                    }}
                </div>
            </div>
        </div>
    }
}
