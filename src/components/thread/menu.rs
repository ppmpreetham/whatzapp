use blenderui::prelude::*;
use blenderui::vlist::{ItemSource, List, VecSource};

use super::dock::Anchor;
use super::style::{plain, Style, MINE};
use crate::backend::event;
use crate::backend::kind::Kind;
use crate::backend::model::DELETED;
use crate::storage::messages;

const WIDTH: f32 = 192.0;
const ROW: f32 = 36.0;
const ITEM: &str = "px-3 py-2 text-sm cursor-pointer hover:bg-[color:var(--wz-chip)]";

#[derive(Clone)]
pub struct Kin {
    chat: String,
    id: String,
    revocable: bool,
    editable: bool,
    forwardable: bool,
}

#[derive(Clone)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub anchor: Option<Anchor>,
    pub kin: Kin,
    pub bound: (f32, f32),
}

#[must_use]
pub fn kin(i: usize, list: &List<VecSource, Style>, chat: &str) -> Option<Kin> {
    let (message, record) = (list.source.get(i)?, list.source.id_at(i)?);
    let style = &list.style;
    let rich = style.pictures.contains_key(&record) || style.documents.contains_key(&record) || style.audios.contains_key(&record) || style.polls.contains_key(&record);
    let live = message.sender == MINE && plain(&message.text) != DELETED;
    let id = style.keys.get(&record)?.clone();
    let forwardable = plain(&message.text) != DELETED && messages::stored(chat, &id).is_some_and(|row| matches!(row.kind, Kind::Text | Kind::Image | Kind::Document | Kind::Audio | Kind::Sticker));
    Some(Kin { chat: chat.into(), id, revocable: live, editable: live && !rich && !message.text.is_empty(), forwardable })
}

impl Kin {
    fn delete(&self, everyone: bool) {
        event::delete(&self.chat, &self.id, everyone);
    }
}

#[component]
pub fn Menu(spot: Spot, menu: Signal<Option<Spot>>, open: Signal<Option<Anchor>>, edit: Signal<Option<(String, String)>>, forward: Signal<Option<(String, String)>>) {
    let (react, text, kin) = (spot.anchor.is_some(), spot.text, spot.kin);
    let (copy, quote, forget, revoke, pass) = (text.clone(), kin.clone(), kin.clone(), kin.clone(), kin.clone());
    let rows = 2 + usize::from(spot.anchor.is_some()) + usize::from(kin.editable) + usize::from(kin.revocable) + usize::from(kin.forwardable);
    let (left, top) = (spot.x.min(spot.bound.0 - WIDTH).max(0.0), spot.y.min(spot.bound.1 - 8.0 - ROW * rows as f32).max(0.0));
    let shut = move |w: &mut blenderui::Window| {
        menu.set(None);
        w.repaint();
    };

    rsx! {
        <div class="absolute inset-0 z-20 pointer-events-none">
            <div class="absolute w-48 py-1 rounded-lg border bg-[color:var(--wz-surface)] pointer-events-auto" style={format!("left:{left}px;top:{top}px;border-color:var(--wz-border)")}>
                {if react { rsx! { <div class={ITEM} onClick={move |_, w, cx| { if let Some(s) = menu.update_untracked(Option::take) { open.set(s.anchor); } shut(w); cx.stop_propagation(); }}>"React"</div> } } else { rsx! { <div /> } }}
                <div class={ITEM} onClick={move |_, w, cx| { w.write_clipboard(&copy); shut(w); cx.stop_propagation(); }}>"Copy"</div>
                {if kin.forwardable { rsx! { <div class={ITEM} onClick={move |_, w, cx| { forward.set(Some((pass.chat.clone(), pass.id.clone()))); shut(w); cx.stop_propagation(); }}>"Forward"</div> } } else { rsx! { <div /> } }}
                {if kin.editable { rsx! { <div class={ITEM} onClick={move |_, w, cx| { edit.set(Some((quote.id.clone(), text.clone()))); w.focus_input("composer"); shut(w); cx.stop_propagation(); }}>"Edit"</div> } } else { rsx! { <div /> } }}
                <div class={ITEM} onClick={move |_, w, cx| { forget.delete(false); shut(w); cx.stop_propagation(); }}>"Delete for me"</div>
                {if kin.revocable { rsx! { <div class={ITEM} onClick={move |_, w, cx| { revoke.delete(true); shut(w); cx.stop_propagation(); }}>"Delete for everyone"</div> } } else { rsx! { <div /> } }}
            </div>
        </div>
    }
}
