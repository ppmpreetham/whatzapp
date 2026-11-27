use blenderui::prelude::*;
use crate::utils;

#[component]
pub fn Syncing() {
    let progress = use_signal(1);
    let percent = progress.get();
    rsx! {
        <div class="ml-2 mr-[18px] mb-2 p-2.5 rounded-xl border flex flex-col gap-2.5" style={utils::style(&[("background-color", "bubble.out.background"), ("color", "bubble.out.foreground"), ("border-color", "primary.background")])}>
            <div class="text-md leading-5 font-medium">"Syncing"</div>
            <div class="text-3xl leading-none font-medium">
                {percent.to_string()}<span class="opacity-60">"%"</span>
            </div>
            <div class="h-6 w-full rounded-xl overflow-hidden" style={utils::style(&[("background-color", "secondary.background")])}>
                <div class="h-full rounded-xl" style={format!("width:{percent}%;{}", utils::style(&[("background-color", "primary.background")]))} />
            </div>
        </div>
    }
}
