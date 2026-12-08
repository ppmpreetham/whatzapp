use whatsapp_rust::download::DownloadLimits;
use whatsapp_rust::prelude::*;
use whatsapp_rust::waproto::buffa::Message as _;

use crate::backend::event::{emit, Event};
use crate::backend::kind::Kind;
use crate::backend::lottie;
use crate::storage::messages::Stored;
use crate::storage::{media, messages};

pub async fn image(client: &Client, chat: String, id: String) {
    let path = fetch(client, &chat, &id).await.unwrap_or_default();
    emit(Event::Image { chat, id, path });
}

async fn fetch(client: &Client, chat: &str, id: &str) -> Option<String> {
    let Stored { hash, desc, kind, .. } = messages::stored(chat, id)?;
    let limits = DownloadLimits::default();
    macro_rules! download {
        ($ty:ty, $name:expr) => {{
            let message = <$ty>::decode_from_slice(&desc).ok()?;
            let name: String = $name(&message);
            (client.download(&message, limits).await, name)
        }};
    }
    let stem = |mime: &Option<String>| kind.file(mime.as_deref().unwrap_or_default());
    let (bytes, name) = match kind {
        Kind::Document => download!(wa::message::DocumentMessage, |m: &wa::message::DocumentMessage| m.file_name.clone().unwrap_or_default()),
        Kind::Audio => download!(wa::message::AudioMessage, |m: &wa::message::AudioMessage| stem(&m.mimetype)),
        Kind::Video | Kind::Gif => download!(wa::message::VideoMessage, |m: &wa::message::VideoMessage| stem(&m.mimetype)),
        Kind::Sticker => download!(wa::message::StickerMessage, |_: &wa::message::StickerMessage| String::new()),
        _ => download!(wa::message::ImageMessage, |_: &wa::message::ImageMessage| String::new()),
    };
    let bytes = bytes.map_err(|e| log::warn!("download {id}: {e}")).ok()?;
    if kind.filed() {
        return media::keep(&hash, &name, &bytes);
    }
    let bytes = if lottie::sealed(&bytes) { lottie::gif(&bytes)? } else { bytes };
    media::save(&hash, &bytes)
}
