use blenderui::prelude::*;

use crate::components::burn::Burn;
use crate::components::forward::Forward;
use crate::components::settings::Settings;
use crate::components::survey::Survey;
use crate::components::upload::Upload;
use crate::components::viewer::Viewer;
use crate::hub::Hub;

#[component]
pub fn Overlay(hub: Hub) {
    rsx! {
        {match hub.settings.get() {
            true => rsx! { <Settings hub={hub} /> },
            false => rsx! { <div /> },
        }}
        {match hub.forward.get() {
            Some(_) => rsx! { <Forward hub={hub} /> },
            None => rsx! { <div /> },
        }}
        {match hub.poll.get() {
            true => rsx! { <Survey hub={hub} /> },
            false => rsx! { <div /> },
        }}
        {match hub.view.get() {
            Some(path) => rsx! { <Viewer path={SharedString::from(path)} view={hub.view} /> },
            None => rsx! { <div /> },
        }}
        {match hub.upload.get() {
            files if files.is_empty() => rsx! { <div /> },
            files => rsx! { <Upload hub={hub} files={files} /> },
        }}
        {match hub.burn.get() {
            Some(code) => rsx! { <div class="absolute inset-0 z-20 pointer-events-none"><Burn data={SharedString::from(code)} done={hub.burn} /></div> },
            None => rsx! { <div /> },
        }}
    }
}
