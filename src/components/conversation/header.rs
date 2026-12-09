use blenderui::prelude::*;

use super::find::Find;
use super::ROUND;
use crate::backend::call::Act;
use crate::backend::event;
use crate::components::roster::Crew;
use crate::hub::Hub;
use crate::components::thread::Chats;
use crate::utils::{cx, initial, is_group};

const CALLS: [(&str, &str, &str, bool); 2] = [("audio", "public/icons/phone.svg", "Audio call", false), ("video", "public/icons/video.svg", "Video call", true)];

#[component]
pub fn Header(name: SharedString, avatar: SharedString, find: Find, inbox: Signal<Chats>, chat: usize, roster: Crew, busy: Signal<bool>, hub: Hub) {
    let initial = initial(&name);
    let members = inbox.with(|c| c.list.get(chat).filter(|c| is_group(&c.jid)).map_or(0, |c| c.roster.len()));

    rsx! {
        <header class="relative z-[2] flex items-center gap-3 px-4 py-3 bg-[color:var(--wz-title)]">
            <span class="shrink-0 size-9 rounded-[18px] overflow-hidden flex items-center justify-center bg-[color:var(--wz-chip)] text-[15px] font-medium">{if avatar.is_empty() { <span>{initial}</span> } else { <img src={crate::storage::avatars::round(&avatar)} class="size-full" /> }}</span>
            <div class={if members > 0 { "flex-1 min-w-0 flex flex-col cursor-pointer" } else { "flex-1 min-w-0 flex flex-col" }} onClick={move |_, w, cx| {
                let jid = inbox.with(|c| c.jid(chat)).filter(|j| is_group(j));
                if let (Some(jid), true) = (jid, members > 0) {
                    event::roster(&jid);
                    roster.show(cx, inbox, chat);
                    w.repaint();
                }
            }}>
                <span class="text-[15px] leading-5 font-medium truncate">{name}</span>
                {if members > 0 {
                    rsx! { <span class="text-xs leading-4 truncate text-[color:var(--wz-muted)]">{format!("{members} member{}", if members == 1 { "" } else { "s" })}</span> }
                } else {
                    rsx! { <span /> }
                }}
            </div>
            <div class="shrink-0 flex gap-1 -mr-1.5">
                <div class={cx(&[ROUND, "size-8 cursor-pointer hover:bg-[color:var(--wz-chip)]"])} onClick={move |_, w, _| { let open = !find.open.get(); find.open.set(open); w.focus_input(if open { "find" } else { "composer" }); }}>
                    <img src="public/icons/search.svg" width="16" height="16" />
                </div>
                <div class={cx(&[ROUND, "size-8 cursor-pointer hover:bg-[color:var(--wz-chip)]"])} onClick={move |_, w, cx| { if let Some(jid) = inbox.with(|c| c.jid(chat)) { hub.toggle(&jid, cx); w.repaint(); } }}>
                    <img src="public/icons/lock.svg" width="16" height="16" />
                </div>
                {for (key, icon, tip, video) in CALLS {
                    <div class="group relative flex">
                        <div class={cx(&[ROUND, "size-8 cursor-pointer hover:bg-[color:var(--wz-chip)]"])} key={key} onClick={move |_, _, _| {
                            let jid = inbox.with(|c| c.jid(chat));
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
