use std::rc::Rc;

use blenderui::prelude::*;
use emojis::Group;

use super::picker::{Pick, Picker};

#[component]
pub fn Emoji(draft: Signal<String>) {
    let open = use_signal(false);
    let group = use_signal(None::<Group>);
    let query = use_signal(String::new());
    let pick: Pick = Rc::new(move |emoji, w| {
        draft.set(format!("{}{emoji}", draft.get()));
        w.focus_input("composer");
    });

    rsx! {
        <div class="relative shrink-0">
            <div class="size-10 rounded-[20px] flex items-center justify-center cursor-pointer transition-[background-color] duration-150 hover:bg-[color:var(--wz-chip)]" onClick={move |_, w, _| { open.set(!open.get()); w.focus_input("emoji"); }}>
                <img src="public/icons/smile.svg" width="22" height="22" />
            </div>
            <div class={if open.get() { "absolute bottom-12 left-0 z-10" } else { "absolute h-0 overflow-hidden" }}>
                <Picker pick={pick.clone()} group={group} query={query} field={SharedString::from("emoji")} />
            </div>
        </div>
    }
}
