use blenderui::prelude::*;

use super::find::Find;
use super::ROUND;
use crate::backend::call::Act;
use crate::backend::event;
use crate::components::thread::Chats;
use crate::utils::{cx, initial, is_group};

const CALLS: [(&str, &str, &str, bool); 2] = [("audio", "public/icons/phone.svg", "Audio call", false), ("video", "public/icons/video.svg", "Video call", true)];

#[component]
pub fn Header(name: SharedString, avatar: SharedString, find: Find, inbox: Signal<Chats>, chat: usize, busy: Signal<bool>) {
    let initial = initial(&name);

    rsx! {
        <header class="relative z-[2] flex items-center gap-3 px-4 py-3 bg-[color:var(--wz-title)]">
            <span class="shrink-0 size-9 rounded-[18px] overflow-hidden flex items-center justify-center bg-[color:var(--wz-chip)] text-[15px] font-medium">{if avatar.is_empty() { <span>{initial}</span> } else { <img src={crate::storage::avatars::round(&avatar)} class="size-full" /> }}</span>
            <div class="flex-1 min-w-0 flex flex-col">
                <span class="text-[15px] leading-5 font-medium truncate">{name}</span>
            </div>
            <div class="shrink-0 flex gap-1 -mr-1.5">
                <div class={cx(&[ROUND, "size-8 cursor-pointer hover:bg-[color:var(--wz-chip)]"])} onClick={move |_, w, _| { let open = !find.open.get(); find.open.set(open); w.focus_input(if open { "find" } else { "composer" }); }}>
                    <img src="public/icons/search.svg" width="16" height="16" />
                </div>
                {for (key, icon, tip, video) in CALLS {
                    <div class="group relative flex">
                        <div class={cx(&[ROUND, "size-8 cursor-pointer hover:bg-[color:var(--wz-chip)]"])} key={key} onClick={move |_, _, _| {
                            let jid = inbox.with(|c| c.list.get(chat).map(|c| c.jid.clone()));
                            if let Some(jid) = jid.filter(|j| !is_group(j) && !busy.get()) {
                                event::call(Act::Dial { peer: jid, video });
                            }
                        }}>
                            <img src={icon} width="16" height="16" />
                        </div>
                        <div class="absolute top-10 right-0 px-2.5 py-1.5 rounded-lg bg-[color:var(--wz-popover)] text-[color:var(--wz-fg)] text-xs leading-4 whitespace-nowrap z-[3] opacity-0 scale-[0.98] transition-[opacity,scale] duration-[50ms] ease-out group-hover:opacity-100 group-hover:scale-100 group-hover:duration-150 group-hover:delay-[80ms]">{tip}</div>
                    </div>
                }}
            </div>
        </header>
    }
}
