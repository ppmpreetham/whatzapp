use blenderui::prelude::*;
use blenderui::vlist::{ItemSource, List, VecSource};

use super::clock::{hhmm, label};
use super::dock::Anchor;
use super::style::{plain, Style, MINE, STATE_AT};
use crate::backend::event::{self, since_epoch};
use crate::backend::kind::Kind;
use crate::backend::model::{State, DELETED};
use crate::components::dot::Dot;
use crate::components::popup::{height, popup, ROW, WIDTH};
use crate::storage::messages;
use crate::utils;

const LINE: f32 = 24.0;
const SHOWN: usize = 5;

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
    place: Option<String>,
}

#[derive(Clone)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub anchor: Option<Anchor>,
    pub kin: Kin,
    pub bound: (f32, f32),
    pub live: bool,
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
    Some(Kin { chat: chat.into(), id, revocable: live && !unsent, editable: live && !unsent && !rich && !message.text.is_empty(), seen, info, forwardable, resendable: live && state == Some(State::Failed), unsent: live && unsent, place: style.kept(record).map(str::to_owned) })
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

#[derive(Clone, Copy, PartialEq)]
enum Act {
    Resend,
    React,
    Copy,
    Place,
    Forward,
    Edit,
    Forget,
    Revoke,
}

impl Act {
    const fn danger(self) -> bool {
        matches!(self, Self::Forget | Self::Revoke)
    }

    const fn label(self, unsent: bool) -> &'static str {
        match (self, unsent) {
            (Self::Resend, _) => "Resend",
            (Self::React, _) => "React",
            (Self::Copy, _) => "Copy",
            (Self::Place, _) => "Show in folder",
            (Self::Forward, _) => "Forward",
            (Self::Edit, _) => "Edit",
            (Self::Forget, true) => "Cancel send",
            (Self::Forget, false) => "Delete for me",
            (Self::Revoke, _) => "Delete for everyone",
        }
    }

    fn run(self, spot: &Spot, w: &mut blenderui::Window, open: Signal<Option<Anchor>>, edit: Signal<Option<(String, String)>>, forward: Signal<Option<(String, String)>>) {
        let kin = &spot.kin;
        match self {
            Self::Resend => kin.resend(),
            Self::React => open.set(spot.anchor.clone()),
            Self::Copy => w.write_clipboard(&spot.text),
            Self::Place => kin.place.iter().for_each(|place| utils::locate(place)),
            Self::Forward => forward.set(Some((kin.chat.clone(), kin.id.clone()))),
            Self::Edit => {
                edit.set(Some((kin.id.clone(), spot.text.clone())));
                w.focus_input("composer");
            }
            Self::Forget => kin.delete(false),
            Self::Revoke => kin.delete(true),
        }
    }
}

#[must_use]
pub fn opened(menu: Signal<Option<Spot>>) -> bool {
    menu.with(|m| m.as_ref().is_some_and(|s| s.live))
}

pub fn shut(menu: Signal<Option<Spot>>) {
    menu.update(|m| m.iter_mut().for_each(|s| s.live = false));
}

#[component]
pub fn Menu(spot: Spot, menu: Signal<Option<Spot>>, open: Signal<Option<Anchor>>, edit: Signal<Option<(String, String)>>, forward: Signal<Option<(String, String)>>) {
    let kin = &spot.kin;
    let rows: Vec<(Act, &'static str, bool)> = [(kin.resendable, Act::Resend), (spot.anchor.is_some(), Act::React), (true, Act::Copy), (kin.place.is_some(), Act::Place), (kin.forwardable, Act::Forward), (kin.editable, Act::Edit), (true, Act::Forget), (kin.revocable, Act::Revoke)]
        .into_iter()
        .filter_map(|(on, act)| on.then_some((act, act.label(kin.unsent), act.danger())))
        .collect();
    let head = if kin.seen.is_empty() { 0.0 } else { ROW } + if kin.info.is_empty() { 0.0 } else { 12.0 + LINE * kin.info.len() as f32 };
    let (left, top) = (spot.x.min(spot.bound.0 - WIDTH).max(0.0), spot.y.min(spot.bound.1 - 8.0 - head - height(rows.len())).max(0.0));
    let top_rows = rsx! {
        <>
            {(!(kin.seen.is_empty())).then(|| rsx! {
                <div class="h-9 px-3 flex items-center gap-2 border-b" style="border-color:var(--wz-border)">
                    <div class="flex items-center">
                        {for (at, jid) in kin.seen.iter().take(SHOWN).enumerate() {
                            <Dot jid={jid.clone()} size={24.0} style={format!("border:2px solid var(--wz-surface);margin-left:{}px", if at == 0 { 0 } else { -8 })} />
                        }}
                        {(kin.seen.len() > SHOWN).then(|| rsx! { <span class="size-6 shrink-0 rounded-full border-2 flex items-center justify-center text-[10px] bg-[color:var(--wz-chip)]" style="border-color:var(--wz-surface);margin-left:-8px">{format!("+{}", kin.seen.len() - SHOWN)}</span> })}
                    </div>
                    <span class="text-xs text-[color:var(--wz-muted)]">{format!("Seen by {}", kin.seen.len())}</span>
                </div>
            })}
            {(!(kin.info.is_empty())).then(|| rsx! {
                <div class="px-3 py-1.5 flex flex-col border-b" style="border-color:var(--wz-border)">
                    {for (name, at) in kin.info.iter() {
                        <div class="h-6 flex items-center justify-between gap-2 text-xs"><span class="text-[color:var(--wz-muted)]">{*name}</span><span>{at.clone()}</span></div>
                    }}
                </div>
            })}
        </>
    };

    popup((left, top), (spot.x - left, spot.y - top), Some(top_rows.into_any_element()), rows, move |act, w, _| {
        menu.with(|m| m.iter().for_each(|spot| act.run(spot, w, open, edit, forward)));
        shut(menu);
    })
}
