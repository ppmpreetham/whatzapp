use blenderui::prelude::*;

use super::archive::Archive;
use super::chip::Chip;
use super::tabs::{tucked, Tab};
use crate::hub::Hub;

#[component]
pub fn Bar(hub: Hub) {
    let tab = hub.tab.get();
    let labels = hub.inbox.with(|c| c.labels.len());
    let (archived, _) = hub.inbox.with(|c| tucked(c, Tab::Archived));

    rsx! {
        <div class="shrink-0">
            {match tab {
                Tab::Archived | Tab::Locked => rsx! { <Archive hub={hub} tab={tab} back={true} /> },
                _ => rsx! { <div class="flex gap-2 ml-2 mr-[18px] mb-2 overflow-x-auto"><Chip hub={hub} tab={Tab::All} /><Chip hub={hub} tab={Tab::Unread} /><Chip hub={hub} tab={Tab::Groups} />{for at in 0..labels { <Chip hub={hub} tab={Tab::Tag(at)} /> }}<div class="shrink-0 size-8 rounded-[16px] border flex items-center justify-center text-sm cursor-pointer text-[color:var(--wz-muted)]" style="border-color:var(--wz-border)" onClick={move |_, _, _| hub.tags.set(true)}>"+"</div></div> },
            }}
            {(archived > 0 && tab != Tab::Archived && tab != Tab::Locked).then(|| rsx! { <Archive hub={hub} tab={Tab::Archived} back={false} /> })}
        </div>
    }
}
