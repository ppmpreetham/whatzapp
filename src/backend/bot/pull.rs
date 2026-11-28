use whatsapp_rust::download::DownloadLimits;
use whatsapp_rust::prelude::*;
use whatsapp_rust::waproto::buffa::Message as _;

use crate::backend::event::{emit, Event};
use crate::storage::{media, messages};

pub async fn image(client: &Client, chat: String, id: String) {
    let path = fetch(client, &chat, &id).await.unwrap_or_default();
    emit(Event::Image { chat, id, path });
}

async fn fetch(client: &Client, chat: &str, id: &str) -> Option<String> {
    let (hash, desc) = messages::desc(chat, id)?;
    let image = wa::message::ImageMessage::decode_from_slice(&desc).ok()?;
    let bytes = client.download(&image, DownloadLimits::default()).await.map_err(|e| log::warn!("download {id}: {e}")).ok()?;
    media::save(&hash, &bytes)
}
