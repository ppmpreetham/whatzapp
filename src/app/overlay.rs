use blenderui::motion::presence;
use blenderui::prelude::*;

use crate::components::burn::Burn;
use crate::components::forward::Forward;
use crate::components::lock::Code;
use crate::components::roster::Roster;
use crate::components::settings::Settings;
use crate::components::sidebar::{opened, Context};
use crate::components::survey::Survey;
use crate::components::tags::Tags;
use crate::components::upload::Upload;
use crate::components::viewer::Viewer;
use crate::hub::Hub;

#[component]
pub fn Overlay(hub: Hub) {
    rsx! {
        {hub.settings.get().then(|| rsx! { <Settings hub={hub} /> })}
        {hub.forward.get().is_some().then(|| rsx! { <Forward hub={hub} /> })}
        {hub.roster.open.get().then(|| rsx! { <Roster inbox={hub.inbox} selected={hub.selected} crew={hub.roster} /> })}
        {hub.code.get().map(|jid| rsx! { <Code hub={hub} jid={jid} /> })}
        {...presence(opened(hub.menu), move || hub.menu.get().map(|point| rsx! { <Context hub={hub} point={point} /> }))}
        {hub.tags.get().then(|| rsx! { <Tags hub={hub} /> })}
        {hub.poll.get().then(|| rsx! { <Survey hub={hub} /> })}
        {hub.view.get().map(|path| rsx! { <Viewer path={SharedString::from(path)} view={hub.view} /> })}
        {Some(hub.upload.get()).filter(|files| !files.is_empty()).map(|files| rsx! { <Upload hub={hub} files={files} /> })}
        {hub.burn.get().map(|code| rsx! { <div class="absolute inset-0 z-20 pointer-events-none"><Burn data={SharedString::from(code)} done={hub.burn} /></div> })}
    }
}
