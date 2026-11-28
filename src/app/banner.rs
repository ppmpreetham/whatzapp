use blenderui::prelude::*;

use crate::utils;

#[component]
pub fn Banner(offline: bool) {
    rsx! {
        {if offline {
            rsx! { <div class="absolute top-0 inset-x-0 z-30 py-1 text-center text-xs" style={utils::style(&[("background-color", "secondary.background"), ("color", "muted.foreground")])}>"Reconnecting..."</div> }
        } else {
            rsx! { <div /> }
        }}
    }
}
