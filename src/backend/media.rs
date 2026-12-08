use whatsapp_rust::prelude::*;

use super::card;
use super::kind::Kind;
use super::poll::poll;
use crate::utils;
use whatsapp_rust::waproto::buffa::Message as _;

#[derive(Default, Clone)]
pub struct Media {
    pub name: String,
    pub w: u32,
    pub h: u32,
    pub size: u64,
    pub mime: String,
    pub hash: String,
    pub desc: Vec<u8>,
    pub thumb: Vec<u8>,
    pub key: Vec<u8>,
    pub cached: bool,
}

fn digest(bytes: Option<&[u8]>) -> String {
    utils::hex(bytes.unwrap_or_default())
}

fn file_of(message: &wa::Message) -> Option<&wa::message::DocumentMessage> {
    message.document_message.as_option().or_else(|| message.document_with_caption_message.as_option()?.message.as_option()?.document_message.as_option())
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
            hash: digest(m.file_sha256.as_deref()),
            desc: m.encode_to_vec(),
            cached: !thumb.is_empty(),
            thumb,
            ..Media::default()
        }
    }};
}

fn cards(message: &wa::Message) -> String {
    let many = message.contacts_array_message.as_option().into_iter().flat_map(|all| all.contacts.iter());
    let vcards = message.contact_message.as_option().into_iter().chain(many).map(|c| c.vcard.as_deref().map_or_else(|| card::build(c.display_name.as_deref().unwrap_or_default(), ""), str::to_owned));
    vcards.collect::<Vec<_>>().join(card::SEP)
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
        Kind::Document => {
            let file = file_of(message)?;
            let mut copy = file.clone();
            copy.jpeg_thumbnail = None;
            let media = Media { name: file.file_name.clone().unwrap_or_default(), size: file.file_length.unwrap_or_default(), mime: file.mimetype.clone().unwrap_or_default(), hash: digest(file.file_sha256.as_deref()), desc: copy.encode_to_vec(), ..Media::default() };
            (kind, file.caption.clone().unwrap_or_default(), Some(media))
        }
        Kind::Video | Kind::Gif => {
            let clip = message.video_message.as_option()?;
            let mut media = media!(clip, jpeg_thumbnail);
            media.name = kind.file(&media.mime);
            (kind, clip.caption.clone().unwrap_or_default(), Some(media))
        }
        Kind::Audio => {
            let clip = message.audio_message.as_option()?;
            let mime = clip.mimetype.clone().unwrap_or_default();
            let media = Media { name: kind.file(&mime), size: clip.file_length.unwrap_or_default(), w: clip.seconds.unwrap_or_default(), hash: digest(clip.file_sha256.as_deref()), desc: clip.encode_to_vec(), thumb: clip.waveform.clone().unwrap_or_default(), mime, ..Media::default() };
            (kind, String::new(), Some(media))
        }
        Kind::Contact => (kind, cards(message), None),
        _ => (kind, format!("[{kind}]"), None),
    })
}
