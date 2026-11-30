use whatsapp_rust::prelude::*;

use super::kind::Kind;
use super::poll::poll;
use whatsapp_rust::waproto::buffa::Message as _;

#[derive(Default)]
pub struct Media {
    pub w: u32,
    pub h: u32,
    pub size: u64,
    pub mime: String,
    pub hash: String,
    pub desc: Vec<u8>,
    pub thumb: Vec<u8>,
    pub cached: bool,
}

macro_rules! media {
    ($message:expr, $thumb:ident) => {{
        let mut m = $message.clone();
        let thumb = m.$thumb.take().unwrap_or_default();
        Media {
            w: m.width.unwrap_or_default(),
            h: m.height.unwrap_or_default(),
            size: m.file_length.unwrap_or_default(),
            mime: m.mimetype.clone().unwrap_or_default(),
            hash: m.file_sha256.as_deref().unwrap_or_default().iter().map(|b| format!("{b:02x}")).collect(),
            desc: m.encode_to_vec(),
            cached: !thumb.is_empty(),
            thumb,
        }
    }};
}

pub fn content(message: &wa::Message) -> Option<(Kind, String, Option<Media>)> {
    let base = message.get_base_message();
    let message = base.lottie_sticker_message.as_option().and_then(|wrapped| wrapped.message.as_option()).unwrap_or(base);
    let kind = Kind::of(message)?;
    Some(match kind {
        Kind::Text => (kind, message.text_content()?.to_string(), None),
        Kind::Poll => (kind, poll(message)?.0, None),
        Kind::Image => {
            let image = message.image_message.as_option()?;
            (kind, image.caption.clone().unwrap_or_default(), Some(media!(image, jpeg_thumbnail)))
        }
        Kind::Sticker => (kind, String::new(), Some(media!(message.sticker_message.as_option()?, png_thumbnail))),
        _ => (kind, format!("[{kind}]"), None),
    })
}
