use blenderui::prelude::*;
use blenderui::vlist::{ItemSource, List, VecSource};

use super::clock::{hhmm, label};
use super::dock::Anchor;
use super::style::{plain, Style, MINE, STATE_AT};
use crate::backend::event::{self, since_epoch};
use crate::backend::kind::Kind;
use crate::backend::model::{State, DELETED};
use crate::components::dot::Dot;
use crate::storage::messages;
use crate::utils;

const WIDTH: f32 = 192.0;
const ROW: f32 = 36.0;
const LINE: f32 = 24.0;
const SHOWN: usize = 5;
const ITEM: &str = "px-3 py-2 text-sm cursor-pointer hover:bg-[color:var(--wz-chip)]";

#[derive(Clone)]
pub struct Kin {
    chat: String,
    id: String,
    revocable: bool,
    editable: bool,
    seen: Vec<String>,
    info: Vec<(&'static str, String)>,
    forwardable: bool,
    resendable: bool,
    unsent: bool,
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
    let group = utils::is_group(chat);
    let seen = if live && group { messages::seen(chat, &id) } else { Vec::new() };
    let state = State::from_repr(message.data.get(STATE_AT).copied().unwrap_or(0));
    let unsent = matches!(state, Some(State::Sending | State::Failed));
    let (delivered, read) = if live { messages::times(chat, &id) } else { (0, 0) };
    let now = since_epoch().as_secs();
    let when = |ts: u64| {
        let day = label(ts, now);
        if day.contains(':') { day } else { format!("{day} {}", hhmm(ts as u32, &mut [0; 5])) }
    };
    let stamps: Vec<(&'static str, String)> = [("Read", read), ("Delivered", delivered)].into_iter().filter(|(_, ts)| *ts > 0).map(|(name, ts)| (name, when(ts))).collect();
    let info = match (live, state) {
        (false, _) => Vec::new(),
        (_, Some(State::Failed)) => vec![("Not sent", String::new())],
        (true, _) if !stamps.is_empty() => stamps,
        (true, _) => vec![(match (group, state) {
            (true, _) => "Not seen yet",
            (_, Some(State::Read)) => "Read",
            (_, Some(State::Delivered)) => "Delivered",
            (_, Some(State::Sent)) => "Sent",
            _ => "Sending",
        }, String::new())],
    };
    let forwardable = plain(&message.text) != DELETED && messages::stored(chat, &id).is_some_and(|row| matches!(row.kind, Kind::Text | Kind::Image | Kind::Video | Kind::Gif | Kind::Document | Kind::Audio | Kind::Sticker));
    Some(Kin { chat: chat.into(), id, revocable: live && !unsent, editable: live && !unsent && !rich && !message.text.is_empty(), seen, info, forwardable, resendable: live && state == Some(State::Failed), unsent: live && unsent })
}

impl Kin {
    fn delete(&self, everyone: bool) {
        if self.unsent {
            event::cancel(&self.chat, &self.id);
        } else {
            event::delete(&self.chat, &self.id, everyone);
        }
    }

    fn resend(&self) {
        event::resend(&self.chat, &self.id);
    }
}

#[component]
pub fn Menu(spot: Spot, menu: Signal<Option<Spot>>, open: Signal<Option<Anchor>>, edit: Signal<Option<(String, String)>>, forward: Signal<Option<(String, String)>>) {
    let (react, text, kin) = (spot.anchor.is_some(), spot.text, spot.kin);
    let (copy, quote, forget, revoke, pass, retry) = (text.clone(), kin.clone(), kin.clone(), kin.clone(), kin.clone(), kin.clone());
    let rows = 2 + usize::from(kin.resendable) + usize::from(spot.anchor.is_some()) + usize::from(kin.editable) + usize::from(kin.revocable) + usize::from(kin.forwardable);
    let head = if kin.seen.is_empty() { 0.0 } else { ROW } + if kin.info.is_empty() { 0.0 } else { 12.0 + LINE * kin.info.len() as f32 };
    let (left, top) = (spot.x.min(spot.bound.0 - WIDTH).max(0.0), spot.y.min(spot.bound.1 - 8.0 - ROW * rows as f32 - head).max(0.0));
    let shut = move |w: &mut blenderui::Window| {
        menu.set(None);
        w.repaint();
    };

    rsx! {
        <div class="absolute inset-0 z-20 pointer-events-none">
            <div class="absolute w-48 py-1 rounded-lg border bg-[color:var(--wz-surface)] pointer-events-auto" style={format!("left:{left}px;top:{top}px;border-color:var(--wz-border)")}>
                {(!(kin.seen.is_empty())).then(|| rsx! {
                        <div class="h-9 px-3 flex items-center gap-2 border-b" style="border-color:var(--wz-border)">
                            <div class="flex items-center">
                                {for (at, jid) in kin.seen.iter().take(SHOWN).enumerate() {
                                    <Dot jid={jid.clone()} size={24.0} style={format!("border:2px solid var(--wz-surface);margin-left:{}px", if at == 0 { 0 } else { -8 })} />
                                }}
                                {if kin.seen.len() > SHOWN {
                                    rsx! { <span class="size-6 shrink-0 rounded-full border-2 flex items-center justify-center text-[10px] bg-[color:var(--wz-chip)]" style="border-color:var(--wz-surface);margin-left:-8px">{format!("+{}", kin.seen.len() - SHOWN)}</span> }
                                } else {
                                    rsx! { <span /> }
                                }}
                            </div>
                            <span class="text-xs text-[color:var(--wz-muted)]">{format!("Seen by {}", kin.seen.len())}</span>
                        </div>
                    })}
                {(!(kin.info.is_empty())).then(|| rsx! {
                        <div class="px-3 py-1.5 flex flex-col border-b" style="border-color:var(--wz-border)">
                            {for (name, at) in kin.info {
                                <div class="h-6 flex items-center justify-between gap-2 text-xs"><span class="text-[color:var(--wz-muted)]">{name}</span><span>{at}</span></div>
                            }}
                        </div>
                    })}
                {(kin.resendable).then(|| rsx! { <div class={ITEM} onClick={move |_, w, cx| { retry.resend(); shut(w); cx.stop_propagation(); }}>"Resend"</div> })}
                {(react).then(|| rsx! { <div class={ITEM} onClick={move |_, w, cx| { if let Some(s) = menu.update_untracked(Option::take) { open.set(s.anchor); } shut(w); cx.stop_propagation(); }}>"React"</div> })}
                <div class={ITEM} onClick={move |_, w, cx| { w.write_clipboard(&copy); shut(w); cx.stop_propagation(); }}>"Copy"</div>
                {(kin.forwardable).then(|| rsx! { <div class={ITEM} onClick={move |_, w, cx| { forward.set(Some((pass.chat.clone(), pass.id.clone()))); shut(w); cx.stop_propagation(); }}>"Forward"</div> })}
                {(kin.editable).then(|| rsx! { <div class={ITEM} onClick={move |_, w, cx| { edit.set(Some((quote.id.clone(), text.clone()))); w.focus_input("composer"); shut(w); cx.stop_propagation(); }}>"Edit"</div> })}
                <div class={ITEM} onClick={move |_, w, cx| { forget.delete(false); shut(w); cx.stop_propagation(); }}>{if kin.unsent { "Cancel send" } else { "Delete for me" }}</div>
                {(kin.revocable).then(|| rsx! { <div class={ITEM} onClick={move |_, w, cx| { revoke.delete(true); shut(w); cx.stop_propagation(); }}>"Delete for everyone"</div> })}
            </div>
        </div>
    }
}
