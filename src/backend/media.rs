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

fn picture(message: &wa::Message) -> Option<(String, Media)> {
    let mut image = message.image_message.as_option()?.clone();
    let thumb = image.jpeg_thumbnail.take().unwrap_or_default();
    let hash = image.file_sha256.as_deref().unwrap_or_default().iter().map(|b| format!("{b:02x}")).collect::<_>();
    let text = image.caption.clone().unwrap_or_default();
    let media = Media {
        w: image.width.unwrap_or_default(),
        h: image.height.unwrap_or_default(),
        size: image.file_length.unwrap_or_default(),
        mime: image.mimetype.clone().unwrap_or_default(),
        hash,
        desc: image.encode_to_vec(),
        cached: !thumb.is_empty(),
        thumb,
    };
    Some((text, media))
}

pub fn content(message: &wa::Message) -> Option<(Kind, String, Option<Media>)> {
    let message = message.get_base_message();
    let kind = Kind::of(message)?;
    Some(match kind {
        Kind::Text => (kind, message.text_content()?.to_string(), None),
        Kind::Poll => (kind, poll(message)?.0, None),
        Kind::Image => picture(message).map(|(text, media)| (kind, text, Some(media)))?,
        _ => (kind, format!("[{kind}]"), None),
    })
}
