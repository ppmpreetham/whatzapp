use blenderui::prelude::*;

use super::burn::Qr;
use crate::backend::{card, event};
use crate::utils;

const SIZE: f32 = 208.0;

pub fn modal(shown: Signal<(String, usize)>, open: Signal<bool>) -> impl IntoElement {
    let (cards, at) = shown.with(|(text, at)| (card::split(text), *at));
    let at = at.min(cards.len().saturating_sub(1));
    let (name, number, scan) = cards.get(at).map_or_else(Default::default, |c| (c.name.to_string(), c.number.to_string(), Some(c.scan())));
    let message = cards.get(at).and_then(|c| Some((c.jid.as_deref()?.to_owned(), c.name.to_owned())));
    let letter = utils::initial(&name);
    let names: Vec<String> = if cards.len() > 1 { cards.into_iter().map(|c| c.name).collect() } else { Vec::new() };

    rsx! {
        <motion.div key="vcard" class="absolute inset-0 z-20 flex items-center justify-center bg-black/50"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1, transition: { duration: 0.25, ease: "power2.out" } }}
            exit={{ opacity: 0, transition: { duration: 0.15, ease: "power2.out" } }}
            onClick={move |_, w, _| { open.set(false); w.repaint(); }}>
            <motion.div class="w-[340px] max-w-[92%] max-h-[92%] overflow-y-auto px-5 py-6 flex flex-col items-center rounded-2xl border bg-[color:var(--wz-surface)] text-[color:var(--wz-fg)]" style="border-color:var(--wz-border)"
                initial={{ opacity: 0, scale: 0.98, y: 12 }}
                animate={{ opacity: 1, scale: 1, y: 0, transition: { duration: 0.35, ease: "power2.out" } }}
                exit={{ opacity: 0, scale: 0.99, transition: { duration: 0.15, ease: "power2.out" } }}
                onClick={move |_, _, cx| cx.stop_propagation()}>
                {if names.is_empty() {
                    rsx! { <div /> }
                } else {
                    rsx! {
                        <motion.div class="w-full mb-5 flex gap-2 overflow-x-auto"
                            initial={{ opacity: 0, y: 12 }}
                            animate={{ opacity: 1, y: 0, transition: { duration: 0.3, delay: 0.1, ease: "power2.out" } }}>
                            {for (i, label) in names.into_iter().enumerate() {
                                <div class={if i == at { "shrink-0 max-w-[150px] h-8 px-3 flex items-center rounded-full text-xs cursor-pointer text-white bg-[color:var(--wz-accent)]" } else { "shrink-0 max-w-[150px] h-8 px-3 flex items-center rounded-full text-xs cursor-pointer bg-[color:var(--wz-chip)]" }}
                                     onClick={move |_, w, _| { shown.update(|s| s.1 = i); w.repaint(); }}><span class="truncate">{label}</span></div>
                            }}
                        </motion.div>
                    }
                }}
                <motion.div class="w-full flex flex-col items-center"
                    initial={{ opacity: 0, y: 12 }}
                    animate={{ opacity: 1, y: 0, transition: { duration: 0.3, delay: 0.1, ease: "power2.out" } }}>
                    <div class="size-14 rounded-full flex items-center justify-center text-xl bg-[color:var(--wz-chip)] text-[color:var(--wz-muted)]">{letter}</div>
                    <span class="mt-3 max-w-full text-center text-base font-semibold leading-5">{name}</span>
                    <span class="mt-1 text-xs text-[color:var(--wz-muted)]">{number}</span>
                </motion.div>
                <motion.div class="mt-5"
                    initial={{ opacity: 0, y: 12 }}
                    animate={{ opacity: 1, y: 0, transition: { duration: 0.3, delay: 0.2, ease: "power2.out" } }}>
                    {match scan {
                        Some(data) => rsx! { <Qr data={SharedString::from(data)} size={SIZE} /> },
                        None => rsx! { <div /> },
                    }}
                </motion.div>
                <motion.div class="mt-4 w-full flex flex-col items-center"
                    initial={{ opacity: 0, y: 12 }}
                    animate={{ opacity: 1, y: 0, transition: { duration: 0.3, delay: 0.3, ease: "power2.out" } }}>
                    <span class="text-xs text-center text-[color:var(--wz-muted)]">"Scan with a phone to add or call"</span>
                    {match message {
                        Some((jid, name)) => rsx! {
                            <motion.div class="mt-4 h-10 px-8 rounded-full flex items-center text-sm font-medium cursor-pointer text-white bg-[color:var(--wz-accent)]"
                                whileTap={{ scale: 0.96, transition: { duration: 0.15, ease: "power2.out" } }}
                                onClick={move |_, w, _| { event::open(&jid, &name); open.set(false); w.repaint(); }}>"Message"</motion.div>
                        },
                        None => rsx! { <div /> },
                    }}
                </motion.div>
            </motion.div>
        </motion.div>
    }
}
