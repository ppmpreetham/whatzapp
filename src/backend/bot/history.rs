use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use whatsapp_rust::prelude::*;
use whatsapp_rust::types::events::Event as Wa;

use super::identity::{canon, junk, normalize};
use super::live::pin;
use super::react::{listed, reaction, tallies, who};
use super::vote::{self, cast};
use crate::backend::event::{emit, since_epoch, Event};
use crate::backend::link::preview;
use crate::backend::media::content;
use crate::backend::model::{Flags, Row, State};
use crate::backend::poll::{poll, Poll};
use crate::backend::quote::quote;
use crate::storage::messages;
use crate::utils;

fn bare(jid: &str) -> String {
    jid.split_once('@').map_or_else(|| jid.into(), |(user, server)| format!("{}@{server}", user.split(':').next().unwrap_or_default()))
}

static CHUNKS: AtomicU32 = AtomicU32::new(0);
const ON_DEMAND: i32 = 6;
const QUIET: Duration = Duration::from_secs(20);

const fn delivered(mine: bool, status: Option<i32>) -> State {
    match (mine, status) {
        (false, _) => State::None,
        (true, Some(3)) => State::Delivered,
        (true, Some(4 | 5)) => State::Read,
        (true, _) => State::Sent,
    }
}

pub async fn sync(event: &Wa, client: &Client) {
    let Wa::HistorySync(sync) = event else { return };
    let progress = sync.get().and_then(|h| h.progress);
    let own = client.pn().map(|j| j.to_non_ad().to_string()).unwrap_or_default();
    let mut events: Vec<Event> = sync
        .get()
        .into_iter()
        .flat_map(|h| &h.conversations)
        .filter(|chat| !junk(&chat.id))
        .flat_map(|chat| {
            let name = chat.name.as_deref().or(chat.display_name.as_deref()).filter(|n| !n.contains('∙')).unwrap_or_default();
            let mut found: Vec<(u64, Event)> = chat
                .messages
                .iter()
                .filter_map(|m| m.message.as_option())
                .flat_map(|info| {
                    let key = info.key.as_option();
                    let ts = info.message_timestamp.unwrap_or_default();
                    let main = info.message.as_option().and_then(|message| {
                        let event = match content(message) {
                            Some((kind, text, media)) => {
                                let mine = key.and_then(|k| k.from_me).unwrap_or(false);
                                let sender = key.and_then(|k| k.participant.as_deref()).filter(|_| !mine && utils::is_group(&chat.id)).map(bare).unwrap_or_default();
                                let by = if sender.is_empty() { String::new() } else { info.push_name.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| utils::user(&sender).into()) };
                                let creator: String = if mine { own.as_str() } else if sender.is_empty() { chat.id.as_str() } else { sender.as_str() }.into();
                                let row = Row { mine, kind, by, from: sender, text, id: key.and_then(|k| k.id.clone()).unwrap_or_default(), ts, pin: false, media, link: preview(message), poll: poll(message).map(|(_, p)| Poll { creator, ..p }), quote: quote(message), state: delivered(mine, info.status.map(|s| s as i32)), ..Row::default() };
                                let who = if mine || !name.is_empty() || utils::is_group(&chat.id) { name } else { info.push_name.as_deref().unwrap_or_default() };
                                Event::Message { chat: chat.id.clone(), name: who.into(), row }
                            }
                            None => pin(message, &chat.id).or_else(|| reaction(message, &chat.id, &who(key))).or_else(|| {
                                let voter = if key.and_then(|k| k.from_me).unwrap_or(false) { own.clone() } else { key.and_then(|k| k.participant.as_deref()).map_or_else(|| chat.id.clone(), bare) };
                                cast(message, &chat.id, &voter, ts)
                            })?,
                        };
                        Some((ts, event))
                    });
                    let readers: Vec<(u64, Event)> = info
                        .user_receipt
                        .iter()
                        .filter(|r| r.read_timestamp.is_some_and(|at| at > 0))
                        .filter_map(|r| Some((ts, Event::Seen { chat: chat.id.clone(), id: key.and_then(|k| k.id.clone())?, who: bare(&r.user_jid) })))
                        .collect();
                    main.into_iter().chain(readers).chain(listed(info, &chat.id).into_iter().map(move |event| (ts, event)))
                })
                .collect();
            found.sort_by_key(|(at, _)| *at);
            let now = since_epoch().as_secs();
            let unread = chat.unread_count.unwrap_or(0).max(u32::from(chat.marked_as_unread.unwrap_or(false)));
            let flags = (sync.sync_type() != ON_DEMAND).then(|| {
                let set = Flags::ARCHIVED.when(chat.archived.unwrap_or(false)) | Flags::PINNED.when(chat.pinned.unwrap_or(0) > 0) | Flags::MUTED.when(chat.mute_end_time.unwrap_or(0) > now);
                Event::Chat { chat: chat.id.clone(), unread: (unread > 0).then_some(unread), flags: set, mask: set }
            });
            found.into_iter().map(|(_, event)| event).chain(flags)
        })
        .collect();
    let pushnames = sync.get().into_iter().flat_map(|h| &h.pushnames).filter_map(|p| Some(Event::Name { chat: p.id.clone()?, name: p.pushname.clone()?, saved: false }));
    events.extend(pushnames);
    for event in &mut events {
        if let Event::Message { row, .. } = event {
            normalize(client, row).await;
        }
        if let Event::Seen { who, .. } = event {
            *who = canon(client, who).await;
        }
        if let Event::Message { chat, .. } | Event::Seen { chat, .. } | Event::Vote { chat, .. } | Event::Pin { chat, .. } | Event::Name { chat, .. } | Event::Chat { chat, .. } | Event::Reaction { chat, .. } = event {
            *chat = canon(client, chat).await;
        }
    }
    messages::save(&mut events);
    tallies(&events);
    vote::tallies(client, &events).await;
    if sync.sync_type() == ON_DEMAND {
        let chats: BTreeSet<&str> = events.iter().filter_map(|e| if let Event::Message { chat, .. } = e { Some(chat.as_str()) } else { None }).collect();
        chats.into_iter().for_each(|chat| emit(Event::Backfilled(chat.into())));
    } else {
        events.into_iter().for_each(emit);
        progress.into_iter().for_each(|percent| emit(Event::Sync(percent.min(99))));
        settle();
    }
}

fn settle() {
    let chunk = CHUNKS.fetch_add(1, Ordering::SeqCst) + 1;
    tokio::spawn(async move {
        tokio::time::sleep(QUIET).await;
        if CHUNKS.load(Ordering::SeqCst) == chunk {
            emit(Event::Sync(100));
        }
    });
}
