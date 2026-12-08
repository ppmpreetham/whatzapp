use blenderui::prelude::*;

use crate::backend::event;
use crate::hub::Hub;
use crate::theme;

const MOST: usize = 12;
const FIELD: &str = "flex-1 min-w-0 bg-transparent border-none outline-none resize-none text-sm leading-5 text-[color:var(--wz-fg)]";
const BOX: &str = "shrink-0 mx-4 mb-2 flex items-center gap-2 min-h-9 px-3.5 rounded-[18px] bg-[color:var(--wz-surface)]";

#[component]
pub fn Survey(hub: Hub) {
    let question = use_signal(String::new());
    let options = use_signal(vec![String::new(), String::new()]);
    let many = use_signal(false);
    let kept: Vec<String> = options.with(|all| all.iter().map(|o| o.trim().to_owned()).filter(|o| !o.is_empty()).collect());
    let ready = !question.get().trim().is_empty() && kept.len() >= 2 && kept.iter().enumerate().all(|(i, o)| !kept[..i].contains(o));
    let count = options.with(Vec::len);

    rsx! {
        <div class="absolute inset-0 z-30 flex items-center justify-center" style={format!("background-color:rgba(0,0,0,0.55);{}", theme::vars())} onClick={move |_, w, _| { hub.poll.set(false); w.repaint(); }}>
            <div class="w-[380px] max-h-[85%] flex flex-col rounded-xl border overflow-hidden bg-[color:var(--wz-bg)] text-[color:var(--wz-fg)]" style="border-color:var(--wz-border)" onClick={move |_, _, cx| cx.stop_propagation()}>
                <div class="shrink-0 px-4 pt-4 pb-2 text-base font-semibold">"New poll"</div>
                <label class={BOX}>
                    <textarea id="poll-question" autofocus="true" class={FIELD} rows="1" live="true" placeholder="Ask a question" value={question.get()}
                              onInput={move |e| question.set(e.value.replace('\n', ""))} />
                </label>
                <div class="shrink-0 px-5 pt-1 pb-1.5 text-xs text-[color:var(--wz-muted)]">"Options"</div>
                <div class="flex-1 min-h-0 overflow-y-auto">
                    {for (at, text) in options.get().into_iter().enumerate() {
                        <label class={BOX}>
                            <textarea class={FIELD} rows="1" live="true" placeholder={format!("Option {}", at + 1)} value={text}
                                      onInput={move |e| options.update(|all| all[at] = e.value.replace('\n', ""))} />
                            {if count > 2 {
                                rsx! { <div class="size-6 shrink-0 rounded-full flex items-center justify-center cursor-pointer text-sm hover:bg-[color:var(--wz-chip)]" onClick={move |_, w, _| { options.update(|all| { all.remove(at); }); w.repaint(); }}>"\u{00D7}"</div> }
                            } else {
                                rsx! { <div /> }
                            }}
                        </label>
                    }}
                </div>
                {if count < MOST {
                    rsx! { <div class="shrink-0 mx-4 mb-2 h-9 px-3.5 flex items-center rounded-[18px] cursor-pointer text-sm text-[color:var(--wz-muted)] hover:bg-[color:var(--wz-chip)]" onClick={move |_, w, _| { options.update(|all| all.push(String::new())); w.repaint(); }}>"Add option"</div> }
                } else {
                    rsx! { <div /> }
                }}
                <div class="shrink-0 mx-4 mb-2 h-9 px-1 flex items-center gap-3 cursor-pointer text-sm" onClick={move |_, w, _| { many.set(!many.get()); w.repaint(); }}>
                    <span class={if many.get() { "size-5 rounded-md flex items-center justify-center text-xs text-white bg-[color:var(--wz-accent)]" } else { "size-5 rounded-md border" }} style="border-color:var(--wz-border)">{if many.get() { "\u{2713}" } else { "" }}</span>
                    "Allow multiple answers"
                </div>
                <div class="shrink-0 p-3 flex items-center justify-end border-t" style="border-color:var(--wz-border)">
                    <div class={if ready { "h-9 px-4 rounded-full flex items-center text-sm cursor-pointer text-white bg-[color:var(--wz-accent)]" } else { "h-9 px-4 rounded-full flex items-center text-sm text-[color:var(--wz-muted)] bg-[color:var(--wz-chip)]" }} onClick={move |_, w, _| {
                        let jid = hub.inbox.with(|c| c.list.get(hub.selected.get()).map(|c| c.jid.clone()));
                        if let (true, Some(jid)) = (ready, jid) {
                            event::poll(&jid, question.get().trim(), kept.clone(), if many.get() { kept.len() as u32 } else { 1 });
                            hub.poll.set(false);
                        }
                        w.repaint();
                    }}>"Create"</div>
                </div>
            </div>
        </div>
    }
}
