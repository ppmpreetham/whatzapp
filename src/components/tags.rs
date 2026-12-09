use blenderui::prelude::*;

use super::modal::modal;

use crate::backend::event;
use crate::hub::Hub;

#[component]
pub fn Tags(hub: Hub) {
    let name = use_signal(String::new());
    let (jid, labels, on) = hub.inbox.with(|c| {
        let chat = c.list.get(hub.selected.get());
        (chat.map(|c| c.jid.clone()), c.labels.clone(), chat.map(|c| c.tags.clone()).unwrap_or_default())
    });
    let rows: Vec<(String, String, bool, Option<String>)> = labels.into_iter().map(|(id, label)| (on.contains(&id), id, label)).map(|(active, id, label)| (id, label, active, jid.clone())).collect();
    let title = hub.inbox.with(|c| c.list.get(hub.selected.get()).map(|c| c.name.clone()).unwrap_or_default());

    rsx! {
        {modal(move || hub.tags.set(false), "w-[340px]", rsx! {
                <div class="shrink-0 px-5 pt-5 pb-1 text-base font-semibold">"Tags"</div>
                <div class="shrink-0 px-5 pb-3 text-xs truncate text-[color:var(--wz-muted)]">{format!("For {title}")}</div>
                <div class="flex-1 min-h-0 overflow-y-auto px-2">
                    {for (id, label, active, target) in rows {
                        <div class="h-10 px-3 flex items-center justify-between rounded-lg cursor-pointer hover:bg-[color:var(--wz-chip)]" onClick={move |_, _, _| if let Some(jid) = &target { event::tag(jid, &id, !active) }}>
                            <span class="truncate text-sm">{label}</span>
                            {active.then(|| rsx! { <span class="size-2 rounded-full bg-[color:var(--wz-accent)]" /> })}
                        </div>
                    }}
                </div>
                <label class="shrink-0 m-4 px-3.5 h-10 flex items-center rounded-full bg-[color:var(--wz-surface)]">
                    <textarea id="tag-name" autofocus="true" class="flex-1 min-w-0 bg-transparent border-none outline-none resize-none text-sm leading-5 text-[color:var(--wz-fg)]" rows="1" live="true" placeholder="New tag" value={name.get()}
                              onInput={move |e| if e.value.contains('\n') {
                                  let text = e.value.trim();
                                  if !text.is_empty() {
                                      event::label(text);
                                  }
                                  name.set(String::new());
                              } else {
                                  name.set(e.value.clone());
                              }} />
                </label>
        })}
    }
}
