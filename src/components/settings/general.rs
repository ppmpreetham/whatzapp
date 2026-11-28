use blenderui::prelude::*;

use crate::hub::Hub;
use crate::prefs;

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
        </div>
    }
}
