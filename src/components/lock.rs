use blenderui::prelude::*;

use super::modal::modal;
use crate::hub::Hub;
use crate::prefs;

const PILL: &str = "h-9 px-5 rounded-full flex items-center text-sm cursor-pointer";

#[component]
pub fn Code(hub: Hub, jid: String) {
    let sure = use_signal(false);

    rsx! {
        {modal(move || hub.code.set(None), "w-[340px]", rsx! {
            {if sure.get() { rsx! { <Passcode hub={hub} jid={jid} /> } } else { rsx! { <Confirm hub={hub} jid={jid} sure={sure} /> } }}
        })}
    }
}

#[component]
fn Confirm(hub: Hub, jid: String, sure: Signal<bool>) {
    rsx! {
        <div class="p-6 flex flex-col gap-4">
            <div class="text-base font-semibold">"Lock this chat?"</div>
            <div class="text-xs leading-5 text-[color:var(--wz-muted)]">"This moves the chat to Locked and hides it from the chat list, search and unread counts. Type your passcode in the search bar to open it."</div>
            <div class="flex gap-2">
                <div class={format!("{PILL} text-white bg-[color:var(--wz-accent)]")} onClick={move |_, w, cx| {
                    if prefs::has_code() {
                        hub.lock(&jid, true, cx);
                        hub.code.set(None);
                    } else {
                        sure.set(true);
                    }
                    w.repaint();
                }}>"Lock chat"</div>
                <div class={format!("{PILL} bg-[color:var(--wz-chip)]")} onClick={move |_, w, _| { hub.code.set(None); w.repaint(); }}>"Cancel"</div>
            </div>
        </div>
    }
}

#[component]
fn Passcode(hub: Hub, jid: String) {
    let short = use_signal(false);

    rsx! {
        <div class="p-6 flex flex-col gap-4">
            <div class="text-base font-semibold">"Create a passcode"</div>
            <div class="text-xs text-[color:var(--wz-muted)]">{format!("At least {} characters. Type it in the search bar any time to open your locked chats.", prefs::MIN)}</div>
            <label class="px-3.5 h-10 flex items-center rounded-full bg-[color:var(--wz-surface)]">
                <textarea id="passcode" autofocus="true" class="flex-1 min-w-0 bg-transparent border-none outline-none resize-none text-sm leading-5 text-[color:var(--wz-fg)]" rows="1" live="true" placeholder="Passcode"
                          onInput={move |e, w, cx| if e.value.contains('\n') {
                              let code = e.value.trim();
                              short.set(code.len() < prefs::MIN);
                              if code.len() >= prefs::MIN {
                                  prefs::set_code(code);
                                  hub.lock(&jid, true, cx);
                                  hub.code.set(None);
                              }
                              w.repaint();
                          } else {
                              short.set(false);
                          }} />
            </label>
            {short.get().then(|| rsx! { <div class="text-xs text-[#ef4444]">"Too short."</div> })}
        </div>
    }
}
