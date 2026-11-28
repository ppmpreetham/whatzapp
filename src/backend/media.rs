use whatsapp_rust::prelude::*;
use whatsapp_rust::waproto::buffa::Message as _;

pub const IMAGE: u8 = 1;

#[derive(Default)]
pub struct Media {
    pub kind: u8,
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
    let text = image.caption.as_deref().filter(|c| !c.is_empty()).unwrap_or("Photo").to_string();
    let media = Media {
        kind: IMAGE,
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

pub fn content(message: &wa::Message) -> Option<(String, Option<Media>)> {
    message.text_content().map(|text| (text.to_string(), None)).or_else(|| picture(message).map(|(text, media)| (text, Some(media))))
}
