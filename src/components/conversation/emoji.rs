use blenderui::prelude::*;
use emojis::Group;

use super::picker::{Pick, Picker};

#[component]
pub fn Emoji(pick: Pick, right: bool) {
    let open = use_signal(false);
    let field = if right { "caption-emoji" } else { "emoji" };
    let group = use_signal(None::<Group>);
    let query = use_signal(String::new());

    rsx! {
        <div class="relative shrink-0">
            <div class="size-10 rounded-[20px] flex items-center justify-center cursor-pointer transition-[background-color] duration-150 bg-[color:var(--wz-chip)] hover:bg-[color:var(--wz-surface)]" onClick={move |_, w, _| { open.set(!open.get()); w.focus_input(field); }}>
                <img src="public/icons/smile.svg" width="22" height="22" />
            </div>
            <div class={if open.get() { if right { "absolute bottom-12 right-0 z-10" } else { "absolute bottom-12 left-0 z-10" } } else { "absolute h-0 overflow-hidden opacity-0 pointer-events-none" }}>
                <Picker pick={pick} group={group} query={query} field={SharedString::from(field)} />
            </div>
        </div>
    }
}
