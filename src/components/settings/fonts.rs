use blenderui::prelude::*;

use super::row::Row;
use crate::fonts::FONTS;
use crate::hub::Hub;

#[component]
pub fn Fonts(hub: Hub) {
    rsx! {
        <div class="flex-1 min-h-0 overflow-y-auto px-6 pb-6">
            <div class="pb-2 text-sm text-[color:var(--wz-muted)]">"Download a font to show a language the interface font lacks."</div>
            {for at in 0..FONTS.len() {
                <Row hub={hub} at={at} />
            }}
        </div>
    }
}
