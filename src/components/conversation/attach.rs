use blenderui::prelude::*;

use crate::backend::dialog;
use crate::backend::kind::Kind;

const ITEMS: [(Kind, &str); 6] = [(Kind::Poll, "poll"), (Kind::Contact, "contact"), (Kind::Document, "document"), (Kind::Image, "photo"), (Kind::Video, "video"), (Kind::Audio, "audio")];

#[component]
pub fn Attach(poll: Signal<bool>, forward: Signal<Option<(String, String)>>) {
    let open = use_signal(false);

    rsx! {
        <div class="relative shrink-0">
            <div class="size-10 rounded-[20px] flex items-center justify-center cursor-pointer transition-[background-color] duration-150 bg-[color:var(--wz-chip)] hover:bg-[color:var(--wz-surface)]" onClick={move |_, _, _| open.set(!open.get())}>
                <img src="public/icons/paperclip.svg" width="22" height="22" />
            </div>
            {match open.get() {
                true => rsx! {
                    <div class="absolute bottom-12 z-10 w-[266px] grid grid-cols-3 gap-1 p-2 rounded-[17px] border bg-[color:var(--wz-surface)]" style="left:-113px;border-color:var(--wz-border)">
                        {for (kind, icon) in ITEMS {
                            <div class="w-20 h-20 flex flex-col items-center justify-center gap-2 rounded-lg cursor-pointer hover:bg-[color:var(--wz-chip)]" onClick={move |_, w, _| {
                                open.set(false);
                                match kind {
                                    Kind::Poll => poll.set(true),
                                    Kind::Contact => forward.set(Some((String::new(), String::new()))),
                                    _ => {}
                                }
                                if matches!(kind, Kind::Document | Kind::Image | Kind::Video | Kind::Audio) {
                                    dialog::pick(kind);
                                }
                                w.repaint();
                            }}>
                                <img src={format!("public/icons/{icon}.svg")} width="26" height="26" />
                                <span class="text-xs text-[color:var(--wz-muted)]">{kind.to_string()}</span>
                            </div>
                        }}
                    </div>
                },
                false => rsx! { <div class="absolute" /> },
            }}
        </div>
    }
}
