use wacore::proto_helpers::MessageExt;
use whatsapp_rust::prelude::*;
use whatsapp_rust::waproto::buffa::Message as _;

use super::publish;
use crate::backend::event::{fresh, since_epoch, Event};
use crate::backend::kind::Kind;
use crate::backend::media::content;
use crate::backend::model::{Row, State};
use crate::storage::messages::{self, Stored};

fn source(kind: Kind, text: &str, desc: &[u8]) -> Option<wa::Message> {
    let mut message = wa::Message::default();
    match kind {
        Kind::Text => return Some(wa::Message::text(text)),
        Kind::Image => message.image_message = MessageField::some(wa::message::ImageMessage::decode_from_slice(desc).ok()?),
        Kind::Document => message.document_message = MessageField::some(wa::message::DocumentMessage::decode_from_slice(desc).ok()?),
        Kind::Video | Kind::Gif => message.video_message = MessageField::some(wa::message::VideoMessage::decode_from_slice(desc).ok()?),
        Kind::Audio => message.audio_message = MessageField::some(wa::message::AudioMessage::decode_from_slice(desc).ok()?),
        Kind::Sticker => message.sticker_message = MessageField::some(wa::message::StickerMessage::decode_from_slice(desc).ok()?),
        _ => return None,
    }
    Some(message)
}

pub async fn forward(client: &Client, chat: String, id: String, to: String) {
    let (Some(Stored { desc, kind, text, .. }), Ok(dest)) = (messages::stored(&chat, &id), to.parse::<Jid>()) else { return };
    let Some(original) = source(kind, &text, &desc) else { return };
    let message = original.prepare_for_forward();
    let fresh = fresh();
    let Ok(message_id) = MessageId::new(&fresh) else { return };
    match client.send(SendRequest::new(&dest, message.clone()).with_options(SendOptions::default().with_message_id(message_id))).await {
        Ok(_) => {
            if let Some((kind, text, media)) = content(&message) {
                let row = Row { mine: true, kind, text, id: fresh, ts: since_epoch().as_secs(), media, state: State::Sent, ..Row::default() };
                publish(Event::Message { chat: to, name: String::new(), row });
            }
        }
        Err(e) => log::error!("forward to {dest} failed: {e}"),
    }
}
