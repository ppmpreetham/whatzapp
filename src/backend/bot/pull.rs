use whatsapp_rust::download::DownloadLimits;
use whatsapp_rust::prelude::*;
use whatsapp_rust::waproto::buffa::Message as _;

use crate::backend::event::{emit, Event};
use crate::backend::kind::Kind;
use crate::backend::lottie;
use crate::storage::messages::Stored;
use crate::storage::{media, messages};
use crate::utils;

pub async fn image(client: &Client, chat: String, id: String) {
    let path = fetch(client, &chat, &id).await.unwrap_or_default();
    emit(Event::Image { chat, id, path });
}

async fn fetch(client: &Client, chat: &str, id: &str) -> Option<String> {
    let Stored { hash, desc, kind, .. } = messages::stored(chat, id)?;
    let limits = DownloadLimits::default();
    let (bytes, name) = match kind {
        Kind::Document => {
            let file = wa::message::DocumentMessage::decode_from_slice(&desc).ok()?;
            (client.download(&file, limits).await, file.file_name.unwrap_or_default())
        }
        Kind::Audio => {
            let clip = wa::message::AudioMessage::decode_from_slice(&desc).ok()?;
            let name = utils::media_name("audio", clip.mimetype.as_deref().unwrap_or_default());
            (client.download(&clip, limits).await, name)
        }
        Kind::Video => {
            let clip = wa::message::VideoMessage::decode_from_slice(&desc).ok()?;
            let name = utils::media_name("video", clip.mimetype.as_deref().unwrap_or_default());
            (client.download(&clip, limits).await, name)
        }
        Kind::Sticker => (client.download(&wa::message::StickerMessage::decode_from_slice(&desc).ok()?, limits).await, String::new()),
        _ => (client.download(&wa::message::ImageMessage::decode_from_slice(&desc).ok()?, limits).await, String::new()),
    };
    let bytes = bytes.map_err(|e| log::warn!("download {id}: {e}")).ok()?;
    if matches!(kind, Kind::Document | Kind::Audio | Kind::Video) {
        return media::keep(&hash, &name, &bytes);
    }
    let bytes = if lottie::sealed(&bytes) { lottie::gif(&bytes)? } else { bytes };
    media::save(&hash, &bytes)
}
