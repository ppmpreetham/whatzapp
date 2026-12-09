use blenderui::motion::{presence, use_motion_value};
use blenderui::prelude::*;
use blenderui::vars;
use blenderui::vlist::variable_list;

use crate::backend::event;
use crate::backend::poll::Poll;
use crate::backend::quote::Quote;
use crate::components::vcard::modal;
use crate::components::thread::{act, save, opened, shut, show, CONTACT, MESSAGE, anchor, copy, download, hover, hovered, plain, answer, attachment, jump, listen, scrub, seek, select, target, visit, voters, zoom, FILE, LINK, OPTION, PLAY, REPLY, SAVE, SEEK, VOTES, Anchor, Ballot, Chats, Dock, Menu, Spot, kin};

#[component]
pub fn Feed(inbox: Signal<Chats>, chat: usize, view: Signal<Option<String>>, reply: Signal<Option<Quote>>, edit: Signal<Option<(String, String)>>, forward: Signal<Option<(String, String)>>) {
    let (thread, jid) = inbox.with(|c| c.list.get(chat).map(|c| (c.thread, c.jid.clone())).unzip());
    let open = use_signal(None::<Anchor>);
    let pointing = use_signal(false);
    let held = use_signal(false);
    let menu = use_signal(None::<Spot>);
    let ballot = use_signal(None::<Poll>);
    let shown = use_signal((String::new(), 0usize));
    let open_card = use_signal(false);
    let away = use_signal(false);
    let fresh = inbox.with(|c| c.list.get(chat).map_or(0, |c| c.fresh));
    let hitting = jid.clone();
    let beat = use_motion_value(0.0);
    let _ = beat.get();
    use_effect!(move || open.set(None), [chat]);

    rsx! {
        <div id="feed" class={if pointing.get() { "relative flex-1 min-h-0 cursor-pointer" } else { "relative flex-1 min-h-0" }}
             onClick={move |_, w, _| if opened(menu) { shut(menu); w.repaint(); }}
             onPointerUp={move |_, _, _| held.update_untracked(|h| *h = false)}
             onPointerMove={move |e, w, cx| {
                 if let (true, Some(thread), Some(at)) = (held.get() && e.buttons & 1 != 0, thread, w.bounds_of("feed")) {
                     thread.update(cx, |state, cx| {
                         if let Some(i) = hovered(state) {
                             let _ = scrub(i, state, e.position.x.0 - at.origin.x);
                             cx.notify();
                         }
                     });
                 }
             }}
             onDoubleClick={move |_, w, cx| {
                 let Some(thread) = thread else { return };
                 let state = thread.read(cx);
                 if let Some(quote) = hovered(state).and_then(|i| inbox.with(|c| c.list.get(chat).and_then(|c| target(i, state, &c.jid)))) {
                     reply.set(Some(quote));
                     w.focus_input("composer");
                     w.repaint();
                 }
             }}
             onContextMenu={move |e, w, cx| {
                 let (Some(thread), Some(at)) = (thread, w.bounds_of("feed")) else { return };
                 let state = thread.read(cx);
                 let Some(i) = hovered(state) else { return };
                 let text = state.source.get(i).map(|m| plain(&m.text).into()).unwrap_or_default();
                 let anchor = inbox.with(|c| c.list.get(chat).map(|c| anchor(i, state, &c.jid))).flatten();
                 let Some(kin) = inbox.with(|c| c.list.get(chat).map(|c| kin(i, state, &c.jid))).flatten() else { return };
                 menu.set(Some(Spot { x: e.position.x.0 - at.origin.x, y: e.position.y.0 - at.origin.y, text, anchor, kin, bound: (at.size.width, at.size.height), live: true }));
                 w.repaint();
             }}>
            {thread.map(|thread| rsx! { {variable_list(&thread)
                    .on_item_click(select)
                    .on_item_hit(move |i, part, list| if let Some(jid) = &hitting {
                        match part {
                            1 => {
                                download(i, list, jid);
                                beat.animate(beat.get() + 1.0, vars! { duration: 6.0, ease: "none" });
                            }
                            2 => open.set(anchor(i, list, jid)),
                            3 => zoom(i, list, view),
                            VOTES => voters(i, list, ballot),
                            FILE => attachment(i, list, jid),
                            SAVE => save(i, list),
                            PLAY => if let Some(secs) = listen(i, list, jid) {
                                beat.animate(beat.get() + 1.0, vars! { duration: secs, ease: "none" });
                            },
                            CONTACT => show(i, list, shown, open_card),
                            MESSAGE => act(i, list, shown, open_card),
                            REPLY => if let Some((id, loaded)) = jump(i, list) {
                                event::reach(jid, &id, loaded);
                            },
                            n if (SEEK..=SEEK + 1000).contains(&n) => {
                                held.update_untracked(|h| *h = true);
                                if let Some(secs) = seek(i, list, n - SEEK) {
                                    beat.animate(beat.get() + 1.0, vars! { duration: secs, ease: "none" });
                                }
                            }
                            n if n >= OPTION => answer(i, (n - OPTION) as usize, list, jid),
                            n if n >= LINK => visit(i, n - LINK, list),
                            _ => {}
                        }
                    })
                    .on_item_hover(move |i, list| if open.get().is_none() { hover(i, list) })
                    .on_part_hover(move |part| if pointing.get() != (part != 0) { pointing.set(part != 0) })
                    .on_copy(copy)
                    .on_view_change(move |info| {
                        let behind = info.range.end < info.count;
                        away.set(behind);
                        if !behind {
                            inbox.update_untracked(|c| c.list.iter_mut().skip(chat).take(1).for_each(|c| c.fresh = 0));
                        }
                        if let (0, Some(jid)) = (info.range.start, &jid) {
                            event::older(jid, info.count);
                        }
                    })
                    .size_full()} })}
            {thread.filter(|_| away.get()).map(|thread| rsx! {
                <motion.div class="absolute right-[26px] bottom-[72px] z-[2] size-10 rounded-full flex items-center justify-center cursor-pointer border shadow-lg bg-[color:var(--wz-surface)]" style="border-color:var(--wz-border)"
                    initial={{ opacity: 0, scale: 0.8 }}
                    animate={{ opacity: 1, scale: 1, transition: { duration: 0.2, ease: "power3.out" } }}
                    whileTap={{ scale: 0.96, transition: { duration: 0.15, ease: "power2.out" } }}
                    onClick={move |_, w, cx| {
                        thread.update(cx, |state, cx| {
                            state.view.scroll_to_end();
                            cx.notify();
                        });
                        w.repaint();
                        cx.stop_propagation();
                    }}>
                    <img class="mt-0.5" src="public/icons/down.svg" width="22" height="22" />
                    {(fresh > 0).then(|| rsx! { <span class="absolute -top-2 left-0 right-0 flex justify-center"><span class="min-w-5 h-5 px-1.5 rounded-full flex items-center justify-center text-[11px] font-medium text-white bg-[color:var(--wz-accent)]">{fresh.to_string()}</span></span> })}
                </motion.div>
            })}
            {open.get().is_some().then(|| rsx! { <Dock open={open} /> })}
            {ballot.get().map(|poll| rsx! { <Ballot poll={poll} shown={ballot} /> })}
            {...presence(open_card.get(), move || modal(shown, open_card))}
            {...presence(opened(menu), move || menu.get().map(|spot| rsx! { <Menu spot={spot} menu={menu} open={open} edit={edit} forward={forward} /> }))}
        </div>
    }
}
