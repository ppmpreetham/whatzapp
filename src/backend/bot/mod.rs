mod call;
mod contacts;
mod file;
mod forward;
mod group;
mod history;
mod identity;
mod labels;
mod mark;
mod live;
mod pull;
mod react;
mod receipts;
mod revise;
mod send;
mod vote;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc::UnboundedReceiver;
use wacore::store::device::{default_history_sync_config, DevicePropsOverride};
use whatsapp_rust::prelude::*;
use whatsapp_rust::types::events::ConnectFailureReason;
use whatsapp_rust::waproto::whatsapp::device_props::PlatformType;
use whatsapp_rust::{ProtocolTerminalReason, RunCompletionReason};

use super::avatar;
use super::event::{emit, Event, Outgoing};
use super::journal::{self, Journal};
use crate::storage::{db, messages};

pub enum Exit {
    LoggedOut,
    Dropped,
    Failed(String),
}

const RETRY: Duration = Duration::from_secs(10);

static LOGGED_OUT: AtomicBool = AtomicBool::new(false);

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
                tokio::join!(avatar::mine(&client), send::drain(&client), async {
                    journal::resume(&client).await;
                    contacts::resync(&client).await;
                });
            });
        })
        .on_logged_out(|_| async { LOGGED_OUT.store(true, Ordering::SeqCst) })
        .on_event_for(&[EventKind::HistorySync, EventKind::Receipt, EventKind::ContactUpdate, EventKind::LockChatUpdate, EventKind::LabelEditUpdate, EventKind::LabelAssociationUpdate, EventKind::ArchiveUpdate, EventKind::MarkChatAsReadUpdate, EventKind::PinUpdate, EventKind::MuteUpdate, EventKind::IncomingCall, EventKind::MissedCall, EventKind::CallEndedElsewhere], |event, client| async move {
            history::sync(&event, &client).await;
            receipts::receipt(&event, &client).await;
            contacts::contact(&event, &client).await;
            labels::sync(&event, &client).await;
            mark::sync(&event, &client).await;
            receipts::marks(&event, &client).await;
            call::event(&event, &client).await;
        })
        .on_message(|ctx| async move { live::incoming(&ctx).await })
        .build()
        .await;
    let bot = match bot {
        Ok(bot) => bot,
        Err(e) => return Exit::Failed(e.to_string()),
    };
    let client = bot.client();
    let run = bot.run();
    tokio::pin!(run);
    let mut retry = tokio::time::interval(RETRY);
    let reason = loop {
        tokio::select! {
            reason = &mut run => break reason,
            Some(out) = outbox.recv() => {
                tokio::spawn(handle(Arc::clone(&client), out));
            }
            _ = retry.tick() => send::drain(&client).await,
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

fn publish(mut event: Event) {
    messages::save(std::slice::from_mut(&mut event));
    emit(event);
}

async fn handle(client: Arc<Client>, out: Outgoing) {
    match out {
        Outgoing::Resend { chat, id } => send::resend(&client, &chat, &id).await,
        Outgoing::Text { chat, kind, text, id, quote, mentions } => send::enqueue(&client, chat, kind, text, id, quote, mentions).await,
        Outgoing::Cancel { chat, id } => revise::cancel(chat, id),
        Outgoing::Poll { chat, name, options, most } => vote::create(&client, chat, name, options, most).await,
        Outgoing::Reach { chat, id, loaded } => send::reach(chat, &id, loaded),
        Outgoing::Older { chat, loaded } => send::older(&client, chat, loaded).await,
        Outgoing::React { chat, id, mine, emoji } => send::react(&client, chat, id, mine, emoji).await,
        Outgoing::Download { chat, id } => pull::image(&client, chat, id).await,
        Outgoing::File { chat, path, caption, id } => file::enqueue(&client, chat, path, caption, id).await,
        Outgoing::Forward { chat, id, to } => forward::forward(&client, chat, id, to).await,
        Outgoing::Contacts => contacts::resync(&client).await,
        Outgoing::Mark { chat, mark } => mark::apply(&client, chat, mark).await,
        Outgoing::Label { name } => labels::make(&client, name).await,
        Outgoing::Tag { chat, label, on } => labels::tag(&client, chat, label, on).await,
        Outgoing::Members { chat, fresh } => group::members(&client, chat, fresh).await,
        Outgoing::Edit { chat, id, text } => revise::edit(&client, chat, id, text).await,
        Outgoing::Delete { chat, id, everyone } => revise::delete(&client, chat, id, everyone).await,
        Outgoing::Call(act) => call::act(&client, act).await,
        Outgoing::Vote { chat, id, picked } => vote::send(&client, chat, id, picked).await,
        Outgoing::Avatars(chats) => {
            for chat in chats {
                avatar::fetch(&client, chat).await;
            }
        }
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
