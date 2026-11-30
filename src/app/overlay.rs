use blenderui::prelude::*;

use crate::components::burn::Burn;
use crate::components::settings::Settings;
use crate::components::viewer::Viewer;
use crate::hub::Hub;

#[component]
pub fn Overlay(hub: Hub) {
    rsx! {
        {match hub.settings.get() {
            true => rsx! { <Settings hub={hub} /> },
            false => rsx! { <div /> },
        }}
        {match hub.view.get() {
            Some(path) => rsx! { <Viewer path={SharedString::from(path)} view={hub.view} /> },
            None => rsx! { <div /> },
        }}
        {match hub.burn.get() {
            Some(code) => rsx! { <div class="absolute inset-0 z-20 pointer-events-none"><Burn data={SharedString::from(code)} done={hub.burn} /></div> },
            None => rsx! { <div /> },
        }}
    }
}
