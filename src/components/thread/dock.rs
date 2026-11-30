use std::cmp::Ordering;

use blenderui::motion::use_motion_value;
use blenderui::prelude::*;
use blenderui::vars;
use blenderui::vlist::{ItemSource, List, VecSource};

use emojis::Group;

use super::style::{Spots, Style, MINE};
use crate::backend::event;
use crate::components::conversation::{Pick, Picker};

const EMOJI: [(&str, &str); 6] = [
    ("\u{1F44D}", "Like"),
    ("\u{2764}\u{FE0F}", "Love"),
    ("\u{1F602}", "Haha"),
    ("\u{1F62E}", "Wow"),
    ("\u{1F622}", "Sad"),
    ("\u{1F64F}", "Thanks"),
];
const WIDTH: f32 = 302.0;
const SHEET_W: f32 = 304.0;
const SHEET_H: f32 = 340.0;
const HEIGHT: f32 = 62.0;
const PITCH: f32 = 40.0;
const EDGE: f32 = 12.8;
const GLYPH: f32 = 7.0;
const TAG: f32 = 16.0;
const LAST: usize = EMOJI.len() - 1;
const PEAK: f32 = 1.833;
const GLYPH_BOX: f32 = 66.0;
const CELL: f32 = 36.0;
const FONT: f32 = 48.0;
pub const BUTTON: f32 = 24.0;

#[derive(Clone)]
pub struct Anchor {
    spots: Spots,
    record: u64,
    jid: String,
    id: String,
    mine: bool,
}

pub fn hovered(list: &List<VecSource, Style>) -> Option<usize> {
    list.source.index_of(list.style.hovered?)
}

pub fn hover(item: Option<usize>, list: &mut List<VecSource, Style>) {
    list.style.hovered = item.and_then(|i| list.source.id_at(i));
}

pub fn anchor(item: usize, list: &List<VecSource, Style>, jid: &str) -> Option<Anchor> {
    let record = list.source.id_at(item)?;
    list.style.buttons().borrow().get(&record)?;
    let id = list.style.keys.get(&record)?.clone();
    Some(Anchor { spots: list.style.buttons(), record, jid: jid.into(), id, mine: list.source.get(item)?.sender == MINE })
}

pub fn choose(open: Signal<Option<Anchor>>, emoji: &str) {
    if let Some(at) = open.get() {
        event::react(&at.jid, &at.id, at.mine, emoji);
    }
    open.set(None);
}

#[component]
pub fn Dock(open: Signal<Option<Anchor>>) {
    let near = use_signal(None::<usize>);
    let tick = use_motion_value(0.0);
    use_effect!(move || { tick.animate(1.0, vars! { duration: 3600.0, ease: "none" }); }, []);
    let _ = tick.get();
    let (x, y, mine) = open.get().and_then(|at| at.spots.borrow().get(&at.record).map(|b| (b.x, b.y, at.mine))).unwrap_or((8.0, 118.0, false));
    let (left, top) = ((if mine { x + BUTTON - WIDTH } else { x }).max(8.0), (y - HEIGHT - 8.0).max(56.0));
    let (sheet_left, sheet_top) = ((if mine { x + BUTTON - SHEET_W } else { x }).max(8.0), (top + HEIGHT - SHEET_H).max(8.0));
    let shrunk = use_signal(false);
    let more = use_signal(false);
    let group = use_signal(None::<Group>);
    let query = use_signal(String::new());
    let size = |i: usize| if near.get() == Some(i) { 1.833 } else if shrunk.get() { 0.833 } else { 1.0 };
    let shift = |i: usize| near.get().map_or(0.0, |h| match i.cmp(&h) { Ordering::Less => -(4.333 + 8.667 * i as f32), Ordering::Equal => -20.0 + 8.0 * (LAST - i) as f32, Ordering::Greater => 4.333 + 8.667 * (LAST - i) as f32 });

    rsx! {
        <div class="absolute inset-0 z-10" onClick={move |_, _, _| open.set(None)}>
            <div class={if more.get() { "absolute" } else { "absolute h-0 overflow-hidden" }} style={format!("left:{sheet_left}px;top:{sheet_top}px")} onClick={move |_, _, cx| cx.stop_propagation()}>
                <Picker pick={Pick::React(open)} group={group} query={query} field={SharedString::from("react")} />
            </div>
            {match more.get() {
                true => rsx! { <div /> },
                false => rsx! {
                <motion.div class="absolute flex" style={format!("left:{left}px;top:{top}px")}
                    initial={{ scale: 0.6, opacity: 0, y: 12 }}
                    animate={{ scale: 1, opacity: 1, y: 0, transition: { type: "spring", stiffness: 520, damping: 26 } }}
                    onMouseEnter={move |_, _, _| shrunk.set(true)}
                    onMouseLeave={move |_, _, _| { shrunk.set(false); near.set(None); }}>
                    <motion.div class="absolute inset-0 rounded-[30px] border origin-bottom bg-[color:var(--wz-surface)]" style="border-color:var(--wz-border)"
                        animate={{ scaleY: if shrunk.get() { 0.833 } else { 1.0 }, y: if shrunk.get() { -3.3 } else { 0.0 }, transition: { type: "spring", stiffness: 260, damping: 28 } }} />
                    <div class="relative flex items-end gap-1 px-3 py-3">
                    {for (i, (emoji, _)) in EMOJI.into_iter().enumerate() {
                        <motion.div class="relative size-9 shrink-0 origin-bottom cursor-pointer"
                            animate={{ scale: size(i) / PEAK, x: shift(i), transition: { type: "spring", stiffness: 520, damping: 28 } }}
                            onMouseEnter={move |_, _, _| near.set(Some(i))}
                            onClick={move |_, _, _| choose(open, emoji)}>
                            <div class="absolute flex items-center justify-center leading-none" style={format!("left:{}px;top:{}px;width:{GLYPH_BOX}px;height:{GLYPH_BOX}px;font-size:{FONT}px", (CELL - GLYPH_BOX) / 2.0, CELL - GLYPH_BOX)}>{emoji}</div>
                        </motion.div>
                    }}
                    <div class="size-9 shrink-0 rounded-full flex items-center justify-center cursor-pointer hover:bg-[color:var(--wz-chip)]" onMouseEnter={move |_, _, _| near.set(None)} onClick={move |_, w, cx| { more.set(true); w.focus_input("react"); cx.stop_propagation(); }}>
                        <img src="public/icons/plus.svg" width="20" height="20" />
                    </div>
                    </div>
                    {match near.get() {
                        Some(i) => rsx! { <div class="absolute px-3 py-1.5 rounded-[15px] text-xs font-medium text-white bg-[#1b1f23]" style={format!("top:-50px;left:{}px", EDGE + PITCH * i as f32 + 18.0 + shift(i) - f32::midpoint(EMOJI[i].1.len() as f32 * GLYPH, TAG))}>{EMOJI[i].1}</div> },
                        None => rsx! { <div /> },
                    }}
                </motion.div>
                },
            }}
        </div>
    }
}
