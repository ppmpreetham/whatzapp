use blenderui::prelude::*;

use super::row::{pill, LINE};
use crate::hub::Hub;
use crate::update::{check, install, restart, Stage};

#[component]
pub fn Update(hub: Hub) {
    let stage = hub.update.get();
    let (text, label, live) = stage.line();

    rsx! {
        <div class={LINE} style="border-color:var(--wz-border)">
            <div class="min-w-0 flex flex-col">
                <span class="text-sm">"Updates"</span>
                <span class="text-xs text-[color:var(--wz-muted)]">{text}</span>
            </div>
            <div class={pill(live)} onClick={move |_, _, _| if live {
                match stage.clone() {
                    Stage::Found(release) => install(release),
                    Stage::Ready => restart(),
                    _ => { hub.update.set(Stage::Checking); check() }
                }
            }}>{label}</div>
        </div>
    }
}
