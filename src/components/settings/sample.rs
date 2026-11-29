use blenderui::prelude::*;

use crate::prefs::Embed;

#[component]
pub fn Sample(kind: Embed) {
    let side = kind == Embed::Side;

    rsx! {
        <div class="mt-4 w-[292px] flex flex-col gap-1 p-1.5 rounded-xl bg-[color:var(--wz-surface)]">
            <div class={if side { "flex rounded-lg overflow-hidden bg-[color:var(--wz-chip)]" } else { "flex flex-col rounded-lg overflow-hidden bg-[color:var(--wz-chip)]" }}>
                <div class={if side { "shrink-0 size-[88px] flex items-center justify-center bg-[color:var(--wz-bg)]" } else { "w-full h-[150px] flex items-center justify-center bg-[color:var(--wz-bg)]" }}>
                    <img src="public/icons/phone.svg" width="36" height="36" />
                </div>
                <div class="flex-1 min-w-0 flex flex-col gap-0.5 p-2.5">
                    <span class="text-sm font-medium">"WhatsApp Media Not Downloading? Here's How to Fix It - TechPP"</span>
                    <span class="text-xs truncate text-[color:var(--wz-muted)]">"WhatsApp is not downloading media? Here's a guide"</span>
                    <span class="text-xs text-[color:var(--wz-muted)]">"techpp.com"</span>
                </div>
            </div>
            <div class="px-2 pb-1 text-sm text-[color:var(--wz-accent)]">"https://techpp.com/whatsapp-media-not-downloading"</div>
        </div>
    }
}
