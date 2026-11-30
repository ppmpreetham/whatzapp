use blenderui::prelude::*;

use super::choice::Choice;
use crate::hub::Hub;
use crate::icons::PACKS;

#[component]
pub fn Icons(hub: Hub) {
    rsx! {
        <div class="flex-1 min-h-0 overflow-y-auto px-6 pb-6">
            <div class="pb-2 text-sm text-[color:var(--wz-muted)]">"Choose the icons shown for files. A full pack knows every file type."</div>
            {for at in 0..PACKS.len() {
                <Choice hub={hub} at={at} />
            }}
        </div>
    }
}
