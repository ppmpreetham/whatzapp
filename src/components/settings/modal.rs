use blenderui::prelude::*;

use super::fonts::Fonts;
use super::general::General;
use super::icons::Icons;
use crate::hub::Hub;
use crate::{prefs, theme};

const TABS: [&str; 3] = ["General", "Fonts", "Icons"];
const PITCH: usize = 36;

#[component]
pub fn Settings(hub: Hub) {
    let tab = use_signal(0usize);
    let hot = use_signal(None::<usize>);
    let _ = hub.prefs.get();
    let glide = prefs::GLIDE.get();

    rsx! {
        <div class="absolute inset-0 z-30 flex items-center justify-center" style={format!("background-color:rgba(0,0,0,0.55);{}", theme::vars())} onClick={move |_, _, _| hub.settings.set(false)}>
            <div class="w-[760px] h-[520px] max-w-[94%] max-h-[92%] flex rounded-xl border overflow-hidden bg-[color:var(--wz-bg)]" style="border-color:var(--wz-border)" onClick={move |_, _, cx| cx.stop_propagation()}>
                <div class="w-48 shrink-0 flex flex-col gap-1 p-3 border-r bg-[color:var(--wz-surface)]" style="border-color:var(--wz-border)">
                    <div class="px-2 pb-2 text-xs text-[color:var(--wz-muted)]">"Options"</div>
                    <div class="relative flex flex-col gap-1">
                        {if glide {
                            rsx! { <div class={format!("absolute left-0 right-0 top-0 h-8 rounded-md bg-[color:var(--wz-chip)] transition-all duration-150 translate-y-[{}px] {}", hot.get().unwrap_or(tab.get()) * PITCH, if hot.get().is_some() { "opacity-100" } else { "opacity-0" })} /> }
                        } else {
                            rsx! { <div /> }
                        }}
                        {for (at, name) in TABS.into_iter().enumerate() {
                            <div class={if tab.get() == at { "relative h-8 px-2 flex items-center rounded-md text-sm cursor-pointer bg-[color:var(--wz-chip)]" } else if glide { "relative h-8 px-2 flex items-center rounded-md text-sm cursor-pointer" } else { "relative h-8 px-2 flex items-center rounded-md text-sm cursor-pointer transition-[background-color] duration-150 hover:bg-[color:var(--wz-chip)]" }}
                                 onHover={move |on, _, _| if *on { hot.set(Some(at)) } else if hot.get() == Some(at) { hot.set(None) }}
                                 onClick={move |_, _, _| tab.set(at)}>{name}</div>
                        }}
                    </div>
                </div>
                <div class="flex-1 min-w-0 flex flex-col">
                    <div class="flex items-center justify-between px-6 py-4">
                        <span class="text-lg font-semibold">{TABS[tab.get()]}</span>
                        <div class="size-8 rounded-md flex items-center justify-center text-xl cursor-pointer hover:bg-[color:var(--wz-chip)]" onClick={move |_, _, _| hub.settings.set(false)}>"\u{00D7}"</div>
                    </div>
                    {match tab.get() {
                        0 => rsx! { <General hub={hub} /> },
                        1 => rsx! { <Fonts hub={hub} /> },
                        _ => rsx! { <Icons hub={hub} /> },
                    }}
                </div>
            </div>
        </div>
    }
}
