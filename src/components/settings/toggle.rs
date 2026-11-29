use blenderui::prelude::*;

use crate::components::thread::restyle;
use crate::hub::Hub;
use crate::prefs::ALL;

#[component]
pub fn Toggle(hub: Hub, at: usize) {
    let _ = hub.prefs.get();
    let flag = ALL[at];
    let (on, locked) = (flag.get(), flag.locked());

    rsx! {
        <div class={if locked { "flex items-center justify-between gap-4 py-3 border-b opacity-40" } else { "flex items-center justify-between gap-4 py-3 border-b" }} style="border-color:var(--wz-border)">
            <div class="min-w-0 flex flex-col">
                <span class="text-sm">{flag.label}</span>
                <span class="text-xs text-[color:var(--wz-muted)]">{flag.hint}</span>
            </div>
            <div class={if on { "shrink-0 w-9 h-5 rounded-[10px] flex items-center cursor-pointer bg-[color:var(--wz-accent)]" } else { "shrink-0 w-9 h-5 rounded-[10px] flex items-center cursor-pointer bg-[color:var(--wz-chip)]" }}
                 onClick={move |_, w, cx| {
                     if !flag.locked() {
                         flag.flip();
                         hub.prefs.set(hub.prefs.get() + 1);
                         hub.inbox.update(|c| restyle(c, cx));
                         w.repaint();
                     }
                 }}>
                <div class={if on { "size-4 rounded-[8px] ml-[18px] bg-white" } else { "size-4 rounded-[8px] ml-0.5 bg-white" }} />
            </div>
        </div>
    }
}
