use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use whatsapp_rust::prelude::*;
use wacore::types::presence::ReceiptType;
use whatsapp_rust::types::events::{ConnectFailureReason, Event as Wa};
use wacore::store::device::{default_history_sync_config, DevicePropsOverride};
use whatsapp_rust::waproto::whatsapp::device_props::PlatformType;
use whatsapp_rust::{AppStateResyncMode, ProtocolTerminalReason, RunCompletionReason, WAPatchName};

use tokio::sync::mpsc::UnboundedReceiver;

use super::event::{emit, Event, Outgoing, Row, State};
use super::media::{content, Media};
use super::avatar;
use super::journal::{self, Journal};
use crate::storage::messages::PAGE;
use crate::storage::{db, messages};

pub enum Exit {
    LoggedOut,
    Dropped,
    Failed(String),
}

static ASKED: std::sync::Mutex<BTreeSet<String>> = std::sync::Mutex::new(BTreeSet::new());
static LOGGED_OUT: AtomicBool = AtomicBool::new(false);
static CHUNKS: AtomicU32 = AtomicU32::new(0);
const ON_DEMAND: i32 = 6;
const QUIET: Duration = Duration::from_secs(20);

pub async fn run(outbox: &mut UnboundedReceiver<Outgoing>) -> Exit {
    let store = match db::open().await {
        Ok(store) => store,
        Err(e) => return Exit::Failed(e),
    };
    let bot = Bot::builder()
        .with_backend(store)
        .with_device_props(full_history())
        .with_history_sync_durability_hook(Journal)
        .on_qr_code(|code, _| async move { emit(Event::Qr(code)) })
        .on_connected(|client| async move {
            emit(Event::Connected);
            tokio::spawn(async move {
                journal::resume(&client).await;
                names(&client).await;
            });
        })
        .on_logged_out(|_| async { LOGGED_OUT.store(true, Ordering::SeqCst) })
        .on_event_for(&[EventKind::HistorySync, EventKind::Receipt, EventKind::ContactUpdate, EventKind::ArchiveUpdate, EventKind::MarkChatAsReadUpdate, EventKind::PinUpdate], |event, client| async move {
            history(&event, &client).await;
            receipt(&event, &client).await;
            contact(&event, &client).await;
            marks(&event, &client).await;
        })
        .on_message(|ctx| async move { live(&ctx).await })
        .build()
        .await;
    let bot = match bot {
        Ok(bot) => bot,
        Err(e) => return Exit::Failed(e.to_string()),
    };
    let client = bot.client();
    let run = bot.run();
    tokio::pin!(run);
    let reason = loop {
        tokio::select! {
            reason = &mut run => break reason,
            Some(out) = outbox.recv() => {
                tokio::spawn(handle(Arc::clone(&client), out));
            }
        }
    };
    if LOGGED_OUT.swap(false, Ordering::SeqCst) || removed(&reason) {
        Exit::LoggedOut
    } else {
        Exit::Dropped
    }
}

fn full_history() -> DevicePropsOverride {
    DevicePropsOverride::new()
        .with_os("WhatZapp")
        .with_platform_type(PlatformType::UWP)
        .with_require_full_sync(true)
        .with_history_sync_config(default_history_sync_config().with_full_sync_days_limit(365).with_on_demand_ready(true).with_complete_on_demand_ready(true))
}

fn pin(message: &wa::Message, chat: &str) -> Option<Event> {
    let pin = message.pin_in_chat_message.as_option()?;
    let id = pin.key.as_option()?.id.clone()?;
    let on = !matches!(pin.r#type, Some(wa::message::pin_in_chat_message::Type::UnpinForAll));
    Some(Event::Pin { chat: chat.into(), id, on })
}

fn junk(chat: &str) -> bool {
    chat.ends_with("@broadcast") || chat.ends_with("@newsletter")
}

async fn canon(client: &Client, chat: &str) -> String {
    let mapped = match chat.parse::<Jid>() {
        Ok(jid) => client.get_lid_pn_entry(&jid).await.ok().flatten().filter(|_| jid.server.is_lid_family()),
        Err(_) => None,
    };
    mapped.map_or_else(|| chat.into(), |entry| format!("{}@s.whatsapp.net", entry.phone_number))
}

async fn live(ctx: &MessageContext) {
    let source = &ctx.info.source;
    let chat = canon(&ctx.client, &source.chat.to_string()).await;
    if junk(&chat) {
        return;
    }
    let name = if source.is_from_me || source.is_group { "" } else { &ctx.info.push_name };
    let message = |(text, media): (String, Option<Media>)| {
        let row = Row { mine: source.is_from_me, text, id: ctx.info.id.to_string(), ts: ctx.info.timestamp.timestamp() as u64, pin: false, media, state: if source.is_from_me { State::Sent } else { State::None } };
        Event::Message { chat: chat.as_str().into(), name: name.into(), row }
    };
    log::info!("live {} from {chat} offline={} text={}", ctx.info.id, ctx.info.is_offline, ctx.message.text_content().is_some());
    if let Some(mut event) = content(&ctx.message).map(message).or_else(|| pin(&ctx.message, &chat)) {
        let unread = !source.is_from_me && matches!(event, Event::Message { .. });
        messages::save(std::slice::from_mut(&mut event));
        emit(event);
        if unread {
            let mut event = Event::Unread(chat);
            messages::save(std::slice::from_mut(&mut event));
            emit(event);
        }
    }
}

fn status(chat: &str, id: &str, state: State) {
    let mut event = Event::Status { chat: chat.into(), id: id.into(), state };
    messages::save(std::slice::from_mut(&mut event));
    emit(event);
}

async fn names(client: &Client) {
    if db::contacts_due() {
        match client.resync_app_state([WAPatchName::CriticalUnblockLow, WAPatchName::RegularLow], AppStateResyncMode::Snapshot).await {
            Ok(report) if report.all_synced() => db::contacts_done(),
            other => log::warn!("contacts resync: {other:?}"),
        }
    }
}

async fn contact(event: &Wa, client: &Client) {
    let Wa::ContactUpdate(c) = event else { return };
    let name = c.action.full_name.as_deref().or(c.action.first_name.as_deref()).unwrap_or_default().trim();
    if !name.is_empty() {
        let explicit = c.action.pn_jid.clone().filter(|pn| pn.ends_with("@s.whatsapp.net"));
        let chat = match explicit {
            Some(pn) => pn,
            None => canon(client, &c.jid.to_string()).await,
        };
        log::debug!("contact {} pn={:?} lid={:?} name={name} -> {chat}", c.jid, c.action.pn_jid, c.action.lid_jid);
        if chat.ends_with("@lid") {
            log::warn!("contact {name} left under {chat}");
        }
        let mut event = Event::Name { chat, name: name.into(), saved: true };
        messages::save(std::slice::from_mut(&mut event));
        emit(event);
    }
}

async fn marks(event: &Wa, client: &Client) {
    let (jid, unread, archived, pinned) = match event {
        Wa::ArchiveUpdate(u) => (&u.jid, None, Some(u.action.archived.unwrap_or(true)), None),
        Wa::MarkChatAsReadUpdate(u) => (&u.jid, Some(u32::from(!u.action.read.unwrap_or(true))), None, None),
        Wa::PinUpdate(u) => (&u.jid, None, None, Some(u.action.pinned.unwrap_or(false))),
        _ => return,
    };
    let mut event = Event::Chat { chat: canon(client, &jid.to_string()).await, unread, archived, pinned };
    messages::save(std::slice::from_mut(&mut event));
    emit(event);
}

async fn receipt(event: &Wa, client: &Client) {
    let Wa::Receipt(r) = event else { return };
    let state = match r.r#type {
        ReceiptType::Delivered => State::Delivered,
        ReceiptType::Read => State::Read,
        _ => return,
    };
    let chat = canon(client, &r.source.chat.to_string()).await;
    r.message_ids.iter().for_each(|id| status(&chat, id.as_ref(), state));
}

const fn delivered(mine: bool, status: Option<i32>) -> State {
    match (mine, status) {
        (false, _) => State::None,
        (true, Some(3)) => State::Delivered,
        (true, Some(4 | 5)) => State::Read,
        (true, _) => State::Sent,
    }
}

async fn history(event: &Wa, client: &Client) {
    let Wa::HistorySync(sync) = event else { return };
    let progress = sync.get().and_then(|h| h.progress);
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
                .filter_map(|info| {
                    let message = info.message.as_option()?;
                    let key = info.key.as_option();
                    let ts = info.message_timestamp.unwrap_or_default();
                    let event = match content(message) {
                        Some((text, media)) => {
                            let mine = key.and_then(|k| k.from_me).unwrap_or(false);
                            let row = Row { mine, text, id: key.and_then(|k| k.id.clone()).unwrap_or_default(), ts, pin: false, media, state: delivered(mine, info.status.map(|s| s as i32)) };
                            let who = if mine || !name.is_empty() || chat.id.ends_with("@g.us") { name } else { info.push_name.as_deref().unwrap_or_default() };
                            Event::Message { chat: chat.id.clone(), name: who.into(), row }
                        }
                        None => pin(message, &chat.id)?,
                    };
                    Some((ts, event))
                })
                .collect();
            found.sort_by_key(|(at, _)| *at);
            let unread = chat.unread_count.unwrap_or(0).max(u32::from(chat.marked_as_unread.unwrap_or(false)));
            let flags = (sync.sync_type() != ON_DEMAND).then(|| Event::Chat { chat: chat.id.clone(), unread: (unread > 0).then_some(unread), archived: chat.archived.filter(|&a| a), pinned: (chat.pinned.unwrap_or(0) > 0).then_some(true) });
            found.into_iter().map(|(_, event)| event).chain(flags)
        })
        .collect();
    let pushnames = sync.get().into_iter().flat_map(|h| &h.pushnames).filter_map(|p| Some(Event::Name { chat: p.id.clone()?, name: p.pushname.clone()?, saved: false }));
    events.extend(pushnames);
    for event in &mut events {
        if let Event::Message { chat, .. } | Event::Pin { chat, .. } | Event::Name { chat, .. } | Event::Chat { chat, .. } = event {
            *chat = canon(client, chat).await;
        }
    }
    messages::save(&mut events);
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

async fn handle(client: Arc<Client>, out: Outgoing) {
    match out {
        Outgoing::Text { chat, text, id } => deliver(&client, chat, text, id).await,
        Outgoing::Older { chat, loaded } => older(&client, chat, loaded).await,
        Outgoing::Avatars(chats) => {
            for chat in chats {
                avatar::fetch(&client, chat).await;
            }
        }
    }
}

async fn deliver(client: &Client, chat: String, text: String, id: String) {
    log::info!("sending to {chat}");
    let (Ok(to), Ok(message_id)) = (chat.parse::<Jid>(), MessageId::new(&id)) else { return log::error!("send: bad jid {chat} or id {id}") };
    let request = SendRequest::new(&to, wa::Message::text(text.as_str())).with_options(SendOptions::default().with_message_id(message_id));
    let row = Row { mine: true, text, id: id.clone(), ts: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs(), pin: false, media: None, state: State::None };
    messages::save(&mut [Event::Message { chat: chat.clone(), name: String::new(), row }]);
    match client.send(request).await {
        Ok(_) => {
            log::info!("sent to {to}");
            status(&chat, &id, State::Sent);
        }
        Err(e) => log::error!("send to {to} failed: {e}"),
    }
}

async fn older(client: &Arc<Client>, chat: String, loaded: usize) {
    let rows = messages::before(&chat, loaded, messages::PAGE as usize);
    if rows.is_empty() {
        let first = messages::oldest(&chat).filter(|(_, _, ts)| ASKED.lock().is_ok_and(|mut asked| asked.insert(format!("{chat}:{ts}"))));
        if let (Some((id, mine, ts)), Ok(jid)) = (first, chat.parse::<Jid>()) {
            client.fetch_message_history(&jid, &id, mine, ts as i64, PAGE as i32).await.ok();
        }
    } else {
        emit(Event::Older { chat, rows, loaded });
    }
}

const fn removed(reason: &RunCompletionReason) -> bool {
    matches!(
        reason,
        RunCompletionReason::AutoReconnectDisabled {
            protocol_error: Some(
                ProtocolTerminalReason::ConnectFailure(ConnectFailureReason::LoggedOut)
                    | ProtocolTerminalReason::Conflict(ConflictKind::DeviceRemoved)
            ),
            ..
        }
    )
}
