use blenderui::prelude::*;

use super::fonts::Fonts;
use crate::hub::Hub;
use crate::theme;

#[component]
pub fn Settings(hub: Hub) {
    rsx! {
        <div class="absolute inset-0 z-30 flex items-center justify-center" style={format!("background-color:rgba(0,0,0,0.55);{}", theme::vars())} onClick={move |_, _, _| hub.settings.set(false)}>
            <div class="w-[760px] h-[520px] max-w-[94%] max-h-[92%] flex rounded-xl border overflow-hidden bg-[color:var(--wz-bg)]" style="border-color:var(--wz-border)" onClick={move |_, _, cx| cx.stop_propagation()}>
                <div class="w-48 shrink-0 flex flex-col gap-1 p-3 border-r bg-[color:var(--wz-surface)]" style="border-color:var(--wz-border)">
                    <div class="px-2 pb-2 text-xs text-[color:var(--wz-muted)]">"Options"</div>
                    <div class="px-2 py-1.5 rounded-md text-sm bg-[color:var(--wz-chip)]">"Fonts"</div>
                </div>
                <div class="flex-1 min-w-0 flex flex-col">
                    <div class="flex items-center justify-between px-6 py-4">
                        <span class="text-lg font-semibold">"Fonts"</span>
                        <div class="size-8 rounded-md flex items-center justify-center text-xl cursor-pointer hover:bg-[color:var(--wz-chip)]" onClick={move |_, _, _| hub.settings.set(false)}>"\u{00D7}"</div>
                    </div>
                    <Fonts hub={hub} />
                </div>
            </div>
        </div>
    }
}
