use whatsapp_rust::download::DownloadLimits;
use whatsapp_rust::prelude::*;
use whatsapp_rust::waproto::buffa::Message as _;

use crate::backend::event::{emit, Event};
use crate::backend::kind::Kind;
use crate::backend::lottie;
use crate::storage::{media, messages};

pub async fn image(client: &Client, chat: String, id: String) {
    let path = fetch(client, &chat, &id).await.unwrap_or_default();
    emit(Event::Image { chat, id, path });
}

async fn fetch(client: &Client, chat: &str, id: &str) -> Option<String> {
    let (hash, desc, kind) = messages::desc(chat, id)?;
    let limits = DownloadLimits::default();
    let bytes = match kind {
        Kind::Sticker => client.download(&wa::message::StickerMessage::decode_from_slice(&desc).ok()?, limits).await,
        _ => client.download(&wa::message::ImageMessage::decode_from_slice(&desc).ok()?, limits).await,
    };
    let bytes = bytes.map_err(|e| log::warn!("download {id}: {e}")).ok()?;
    let bytes = if lottie::sealed(&bytes) { lottie::gif(&bytes)? } else { bytes };
    media::save(&hash, &bytes)
}
