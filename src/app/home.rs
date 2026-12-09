use blenderui::prelude::*;

use super::banner::Banner;
use super::keys;
use super::overlay::Overlay;
use crate::components::conversation::Conversation;
use crate::components::sidebar::Panel;
use crate::hub::Hub;
use crate::utils;

#[component]
pub fn Home(hub: Hub, offline: bool) {
    let (name, avatar) = hub.inbox.with(|c| {
        let chat = c.list.get(hub.selected.get());
        (chat.map_or_else(String::new, |c| c.name.clone()), chat.map_or_else(SharedString::default, |c| c.avatar.clone()))
    });

    rsx! {
        <body class="m-0 size-full flex flex-row relative" onKeyDownCapture={move |e, w, cx| keys::handle(e, w, cx, &hub)} style={utils::style(&[("background-color", "background"), ("color", "foreground")])}>
            <Panel hub={hub} />
            <div class="flex-1 min-w-0">
                <Conversation name={name} avatar={avatar} chat={hub.selected.get()} inbox={hub.inbox} find={hub.find} shift={hub.shift} view={hub.view} list={hub.shortcode} reply={hub.reply} edit={hub.edit} forward={hub.forward} poll={hub.poll} roster={hub.roster} busy={hub.busy} hub={hub} />
            </div>
            <div class="absolute top-0 left-0 pointer-events-none">{canvas(move |_, _| { let _ = hub.burst.get(); }).w(px(1.0)).h(px(1.0))}</div>
            <Banner offline={offline} />
            <Overlay hub={hub} />
        </body>
    }
}
