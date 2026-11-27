use std::sync::atomic::{AtomicBool, Ordering};
use whatsapp_rust::prelude::*;
use whatsapp_rust::types::events::{ConnectFailureReason, Event as Wa};
use wacore::store::device::{default_history_sync_config, DevicePropsOverride};
use whatsapp_rust::waproto::whatsapp::device_props::PlatformType;
use whatsapp_rust::{ProtocolTerminalReason, RunCompletionReason};

use tokio::sync::mpsc::UnboundedReceiver;

use super::event::{emit, Event, Outgoing};
use super::store;

pub enum Exit {
    LoggedOut,
    Dropped,
    Failed(String),
}

static LOGGED_OUT: AtomicBool = AtomicBool::new(false);

pub async fn run(outbox: &mut UnboundedReceiver<Outgoing>) -> Exit {
    let store = match store::open().await {
        Ok(store) => store,
        Err(e) => return Exit::Failed(e),
    };
    let bot = Bot::builder()
        .with_backend(store)
        .with_device_props(full_history())
        .on_qr_code(|code, _| async move { emit(Event::Qr(code)) })
        .on_connected(|_| async { emit(Event::Connected) })
        .on_logged_out(|_| async { LOGGED_OUT.store(true, Ordering::SeqCst) })
        .on_event_for(&[EventKind::HistorySync], |event, _| async move { history(&event) })
        .on_message(|ctx| async move { live(&ctx) })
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
            Some(out) = outbox.recv() => deliver(&client, out).await,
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

fn live(ctx: &MessageContext) {
    let source = &ctx.info.source;
    let chat = source.chat.to_string();
    let name = if source.is_from_me || source.is_group { "" } else { &ctx.info.push_name };
    let text = |text: &str| Event::Message { chat: chat.as_str().into(), name: name.into(), mine: source.is_from_me, text: text.into(), id: ctx.info.id.to_string() };
    if let Some(event) = ctx.message.text_content().map(text).or_else(|| pin(&ctx.message, &chat)) {
        store::save(std::slice::from_ref(&event));
        emit(event);
    }
}

fn history(event: &Wa) {
    let Wa::HistorySync(sync) = event else { return };
    let events: Vec<Event> = sync
        .get()
        .into_iter()
        .flat_map(|h| &h.conversations)
        .flat_map(|chat| {
            let name = chat.name.as_deref().or(chat.display_name.as_deref()).unwrap_or_default();
            let mut found: Vec<(u64, Event)> = chat
                .messages
                .iter()
                .filter_map(|m| m.message.as_option())
                .filter_map(|info| {
                    let message = info.message.as_option()?;
                    let key = info.key.as_option();
                    let mine = key.and_then(|k| k.from_me).unwrap_or(false);
                    let id = key.and_then(|k| k.id.clone()).unwrap_or_default();
                    let event = match message.text_content() {
                        Some(text) => Event::Message { chat: chat.id.clone(), name: name.into(), mine, text: text.to_string(), id },
                        None => pin(message, &chat.id)?,
                    };
                    Some((info.message_timestamp.unwrap_or_default(), event))
                })
                .collect();
            found.sort_by_key(|(at, _)| *at);
            found.into_iter().map(|(_, event)| event)
        })
        .collect();
    store::save(&events);
    events.into_iter().for_each(emit);
}

async fn deliver(client: &Client, out: Outgoing) {
    let (Ok(to), Ok(id)) = (out.chat.parse::<Jid>(), MessageId::new(&out.id)) else { return };
    let request = SendRequest::new(&to, wa::Message::text(out.text.as_str())).with_options(SendOptions::default().with_message_id(id));
    store::save(&[Event::Message { chat: out.chat, name: String::new(), mine: true, text: out.text, id: out.id }]);
    client.send(request).await.ok();
}

fn removed(reason: &RunCompletionReason) -> bool {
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
