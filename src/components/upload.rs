use blenderui::prelude::*;

use super::conversation::{Emoji, Pick};
use super::player::Clip;
use super::sight::Sight;
use super::thread::label;
use crate::backend::attachment::Attachment;
use crate::backend::event::{self, since_epoch};
use crate::backend::dialog;
use crate::backend::kind::Kind;
use crate::hub::Hub;
use crate::{icons, theme, utils};

fn send(hub: Hub) {
    let jid = hub.inbox.with(|c| c.list.get(hub.selected.get()).map(|c| c.jid.clone()));
    if let Some(jid) = jid {
        for file in hub.upload.get().iter().filter(|f| f.fits()) {
            event::file(&jid, &file.path, file.caption.trim());
        }
    }
    hub.upload.set(Vec::new());
}

#[component]
pub fn Upload(hub: Hub, files: Vec<Attachment>) {
    let at = use_signal(0usize);
    let now = at.get().min(files.len() - 1);
    let (file, ext) = (&files[now], utils::extension(&files[now].name));
    let mime = utils::mime(&file.name);
    let kind = if ext.is_empty() { "File".to_string() } else { format!("{ext} file") };
    let kind = if mime == "application/octet-stream" { kind } else { format!("{kind} \u{00B7} {mime}") };
    let details = if file.fits() { format!("{} \u{00B7} Modified {}", utils::size(file.size), label(file.modified, since_epoch().as_secs())) } else { format!("{} \u{00B7} Too large to send", utils::size(file.size)) };
    let (shown, seen) = file.view.clone();
    let tiles: Vec<(usize, String, String, String)> = files.iter().enumerate().map(|(i, f)| { let (path, mime) = f.view.clone(); (i, path, mime, icons::path(&f.name)) }).collect();

    rsx! {
        <div class="absolute inset-0 z-30 flex flex-col bg-[color:var(--wz-bg)] text-[color:var(--wz-fg)]" style={theme::vars()}>
            <div class="shrink-0 flex items-center h-14 px-4">
                <div class="size-9 rounded-md flex items-center justify-center text-xl cursor-pointer hover:bg-[color:var(--wz-chip)]" onClick={move |_, w, _| { hub.upload.set(Vec::new()); w.repaint(); }}>"\u{00D7}"</div>
                <span class="flex-1 text-center text-sm">{file.name.clone()}</span>
                <div class="size-9" />
            </div>
            <div class="flex-1 min-h-0 flex items-center justify-center">
                {if seen.starts_with("video/") {
                    rsx! { <Clip path={SharedString::from(shown)} autoplay={false} /> }
                } else if utils::visual(&seen) {
                    rsx! { <Sight path={SharedString::from(shown)} mime={SharedString::from(seen)} icon={SharedString::default()} class={SharedString::from("size-full p-6 object-contain")} /> }
                } else {
                    rsx! {
                    <div class="select-none w-[360px] max-w-full px-6 py-10 flex flex-col items-center gap-1 rounded-2xl bg-[color:var(--wz-surface)]">
                        <img src={icons::path(&file.name)} width="80" height="80" />
                        <span class="mt-4 max-w-full truncate text-base">{file.name.clone()}</span>
                        <span class="text-sm text-[color:var(--wz-muted)]">{kind}</span>
                        <span class="text-sm text-[color:var(--wz-muted)]">{details}</span>
                    </div>
                    }
                }}
            </div>
            <div class="shrink-0 flex justify-center px-4 pb-4">
                <label class="relative w-[560px] max-w-full flex items-center gap-2 min-h-10 pl-3.5 pr-1 rounded-lg bg-[color:var(--wz-surface)] focus-within:bg-[color:var(--wz-chip)]">
                    <textarea id="caption" class="flex-1 min-w-0 py-2.5 bg-transparent border-none outline-none resize-none text-sm leading-5 text-[color:var(--wz-fg)] field-sizing-content max-h-32" rows="1" live="true" placeholder="Add a caption"
                              value={file.caption.clone()}
                              onInput={move |e| {
                                  let v = e.value.replace('\t', "");
                                  let entered = v.ends_with('\n') && !hub.shift.get();
                                  hub.upload.update(|all| all[now].caption = if entered { v.trim_end().to_string() } else { v });
                                  if entered {
                                      send(hub);
                                  }
                              }} />
                    <Emoji pick={Pick::Caption(hub.upload, now)} right={true} />
                </label>
            </div>
            <div class="shrink-0 flex items-center justify-between h-20 px-6 border-t" style="border-color:var(--wz-border)">
                <div class="size-12" />
                <div class="flex items-center gap-2">
                    {for (i, path, mime, icon) in tiles {
                        <div class="group relative size-14">
                            <div class={if i == now { "size-14 rounded-lg flex items-center justify-center cursor-pointer border-2 border-[color:var(--wz-accent)]" } else { "size-14 rounded-lg flex items-center justify-center cursor-pointer border-2 border-transparent hover:bg-[color:var(--wz-chip)]" }}
                                 onClick={move |_, w, _| { at.set(i); w.repaint(); }}>
                                <Sight path={SharedString::from(path)} mime={SharedString::from(mime)} icon={SharedString::from(icon)} class={SharedString::from("size-full object-cover")} />
                            </div>
                            <div class="absolute size-5 rounded-full flex items-center justify-center text-xs cursor-pointer border opacity-0 group-hover:opacity-100 bg-[color:var(--wz-surface)] hover:bg-[color:var(--wz-chip)]" style="top:-6px;right:-6px;border-color:var(--wz-border)"
                                 onClick={move |_, w, cx| {
                                     hub.upload.update(|all| {
                                         all.remove(i);
                                     });
                                     cx.stop_propagation();
                                     w.repaint();
                                 }}>"\u{00D7}"</div>
                        </div>
                    }}
                    <div class="size-14 rounded-lg flex items-center justify-center cursor-pointer border border-[color:var(--wz-border)] hover:bg-[color:var(--wz-chip)]" onClick={move |_, _, _| dialog::pick(Kind::Document)}>
                        <img src="public/icons/plus.svg" width="20" height="20" />
                    </div>
                </div>
                <div class="size-12 rounded-full flex items-center justify-center cursor-pointer bg-[color:var(--wz-accent)]" onClick={move |_, w, _| { send(hub); w.repaint(); }}>
                    <img src="public/icons/send-ready.svg" width="20" height="20" />
                </div>
            </div>
        </div>
    }
}
