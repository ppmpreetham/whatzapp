use whatsapp_rust::prelude::*;

use super::identity::{canon, junk, normalize};
use super::publish;
use super::react::{apply, reaction};
use super::revise::revision;
use super::vote::{self, cast};
use crate::backend::event::Event;
use crate::backend::link::{preview, sharpen};
use crate::backend::kind::Kind;
use crate::backend::media::{content, Media};
use crate::backend::model::{Row, State, ME};
use crate::backend::poll::{poll, Poll};
use crate::backend::quote::quote;

pub fn pin(message: &wa::Message, chat: &str) -> Option<Event> {
    let pin = message.pin_in_chat_message.as_option()?;
    let id = pin.key.as_option()?.id.clone()?;
    let on = !matches!(pin.r#type, Some(wa::message::pin_in_chat_message::Type::UnpinForAll));
    Some(Event::Pin { chat: chat.into(), id, on })
}

pub async fn incoming(ctx: &MessageContext) {
    let source = &ctx.info.source;
    let chat = canon(&ctx.client, &source.chat.to_string()).await;
    if junk(&chat) {
        return;
    }
    let name = if source.is_from_me || source.is_group { "" } else { &ctx.info.push_name };
    let message = |(kind, text, media): (Kind, String, Option<Media>)| {
        let group = source.is_group && !source.is_from_me;
        let by = if !group { "" } else if ctx.info.push_name.is_empty() { source.sender.user.as_str() } else { ctx.info.push_name.as_str() };
        let from = if group { source.sender.to_non_ad().to_string() } else { String::new() };
        let row = Row { mine: source.is_from_me, kind, by: by.into(), from, text, id: ctx.info.id.to_string(), ts: ctx.info.timestamp.timestamp() as u64, pin: false, media, link: preview(&ctx.message), poll: poll(&ctx.message).map(|(_, p)| Poll { creator: source.sender.to_non_ad().to_string(), ..p }), quote: quote(&ctx.message), state: if source.is_from_me { State::Sent } else { State::None }, ..Row::default() };
        Event::Message { chat: chat.as_str().into(), name: name.into(), row }
    };
    log::info!("live {} from {chat} offline={} text={}", ctx.info.id, ctx.info.is_offline, ctx.message.text_content().is_some());
    let by = if source.is_from_me { ME.into() } else { source.sender.to_string() };
    if let Some(event) = reaction(&ctx.message, &chat, &by) {
        apply(event);
    } else if let Some(event) = revision(&ctx.message, &chat) {
        publish(event);
    } else if let Some(event) = cast(&ctx.message, &chat, &source.sender.to_non_ad().to_string(), ctx.info.timestamp.timestamp() as u64) {
        vote::apply(&ctx.client, event).await;
    } else if let Some(mut event) = content(&ctx.message).map(message).or_else(|| pin(&ctx.message, &chat)) {
        if let Event::Message { row, .. } = &mut event {
            normalize(&ctx.client, row).await;
            if let Some(link) = &mut row.link {
                sharpen(&ctx.client, &ctx.message, link).await;
            }
        }
        let unread = !source.is_from_me && matches!(event, Event::Message { .. });
        publish(event);
        if unread {
            publish(Event::Unread(chat));
        }
    }
}
