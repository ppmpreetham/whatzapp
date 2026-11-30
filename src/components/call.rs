use blenderui::prelude::*;

use crate::backend::call::{Act, Call, Filter, Phase, Video};
use crate::backend::event;
use crate::hub::Hub;
use crate::{theme, utils};

const ROUND: &str = "size-12 rounded-full flex items-center justify-center cursor-pointer transition-transform duration-150 active:scale-95";

#[component]
fn Round(icon: SharedString, tone: SharedString, act: Act) {
    let class = format!("{ROUND} {tone}");
    rsx! {
        <div class={class} onClick={move |_, w, _| { event::call(act.clone()); w.repaint(); }}>
            <img src={icon} width="20" height="20" />
        </div>
    }
}

fn status(phase: Phase) -> String {
    match phase {
        Phase::Incoming => "Incoming call".into(),
        Phase::Calling => "Calling\u{2026}".into(),
        Phase::Active(secs) => format!("{}:{:02}", secs / 60, secs % 60),
    }
}

#[component]
pub fn Ring(hub: Hub, call: Call) {
    let Call { peer, phase, muted, video, filter } = call;
    let name = hub.inbox.with(|c| c.list.iter().find(|c| c.jid == peer).map(|c| c.name.clone())).unwrap_or_else(|| utils::user(&peer).into());
    let tone = |lit: bool| SharedString::from(if lit { "bg-[color:var(--wz-accent)]" } else { "bg-[color:var(--wz-chip)]" });
    let icon = |path: &'static str| SharedString::from(path);

    rsx! {
        <div class="size-full flex flex-col bg-[color:var(--wz-surface)] text-[color:var(--wz-fg)]" style={theme::vars()}>
            <div class="shrink-0 px-6 pt-5 pb-3 flex flex-col items-center">
                <span class="max-w-full truncate text-base font-medium">{name}</span>
                <span class="text-sm text-[color:var(--wz-muted)]">{status(phase)}</span>
                {if video == Video::On && filter != Filter::Normal {
                    rsx! { <span class="text-xs text-[color:var(--wz-muted)]">{<&str>::from(filter)}</span> }
                } else {
                    rsx! { <div /> }
                }}
            </div>
            <div class="relative flex-1 min-h-0 flex items-center justify-center">
                {match hub.remote.get() {
                    Some(image) => rsx! { {img().size_full().image(image)} },
                    None => rsx! { <div /> },
                }}
                {match hub.local.get() {
                    Some(image) => rsx! { <div class="absolute bottom-3 right-3 w-24 h-[72px] rounded-lg overflow-hidden">{img().size_full().image(image)}</div> },
                    None => rsx! { <div /> },
                }}
            </div>
            <div class="shrink-0 py-5 flex items-center justify-center gap-4">
                {match phase {
                    Phase::Active(_) => rsx! {
                        <div class="flex items-center gap-4">
                            <Round icon={icon(if muted { "public/icons/mic-off.svg" } else { "public/icons/mic.svg" })} tone={tone(muted)} act={Act::Mute} />
                            <Round icon={icon("public/icons/video.svg")} tone={tone(video != Video::Off)} act={Act::Video} />
                            {if video == Video::On {
                                rsx! { <Round icon={icon("public/icons/filter.svg")} tone={tone(filter != Filter::Normal)} act={Act::Filter} /> }
                            } else {
                                rsx! { <div /> }
                            }}
                        </div>
                    },
                    Phase::Incoming => rsx! { <Round icon={icon("public/icons/phone.svg")} tone={SharedString::from("bg-[color:var(--wz-accent)]")} act={Act::Answer} /> },
                    Phase::Calling => rsx! { <div /> },
                }}
                <Round icon={icon("public/icons/close.svg")} tone={SharedString::from("bg-red-500")} act={Act::Hangup} />
            </div>
        </div>
    }
}
