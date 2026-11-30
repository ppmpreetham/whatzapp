use blenderui::prelude::*;

use crate::fonts::{start, Phase, FONTS};
use crate::hub::Hub;

pub const LINE: &str = "flex items-center justify-between gap-4 py-3 border-b";

pub const fn pill(live: bool) -> &'static str {
    if live {
        "shrink-0 h-8 px-3 rounded-md flex items-center text-sm cursor-pointer bg-[color:var(--wz-chip)]"
    } else {
        "shrink-0 h-8 px-3 rounded-md flex items-center text-sm text-[color:var(--wz-muted)]"
    }
}

#[component]
pub fn Row(hub: Hub, at: usize) {
    let font = &FONTS[at];
    let phase = hub.fonts.with(|m| m.get(font.file).copied().unwrap_or(Phase::Ready));
    let (label, live) = match phase {
        Phase::Ready => ("Download", true),
        Phase::Loading => ("Downloading", false),
        Phase::Done => ("Installed", false),
        Phase::Failed => ("Retry", true),
    };

    rsx! {
        <div class={LINE} style="border-color:var(--wz-border)">
            <div class="min-w-0 flex flex-col">
                <span class="text-sm">{font.language}</span>
                <span class="text-xs text-[color:var(--wz-muted)]">{format!("{} MB", font.megabytes)}</span>
            </div>
            <div class={pill(live)} onClick={move |_, _, _| if live { start(hub, at) }}>{label}</div>
        </div>
    }
}
