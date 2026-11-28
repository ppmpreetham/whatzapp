use blenderui::prelude::*;

use super::archive::Archive;
use super::chip::Chip;
use super::tabs::{self, Tab};
use crate::hub::Hub;

#[component]
pub fn Bar(hub: Hub) {
    let tab = hub.tab.get();
    let (archived, _) = hub.inbox.with(tabs::archived);

    rsx! {
        <div class="shrink-0">
            {match tab {
                Tab::Archived => rsx! { <Archive hub={hub} back={true} /> },
                _ => rsx! { <div class="flex gap-2 ml-2 mr-[18px] mb-2"><Chip hub={hub} tab={Tab::All} /><Chip hub={hub} tab={Tab::Unread} /><Chip hub={hub} tab={Tab::Groups} /></div> },
            }}
            {if archived > 0 && tab != Tab::Archived { rsx! { <Archive hub={hub} back={false} /> } } else { rsx! { <div /> } }}
        </div>
    }
}
