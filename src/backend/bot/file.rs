use std::io::Cursor;

use image::ImageFormat;
use sha2::{Digest, Sha256};
use whatsapp_rust::download::MediaType;
use whatsapp_rust::prelude::*;
use whatsapp_rust::upload::{UploadOptions, UploadResponse};

use super::publish;
use super::receipts::status;
use crate::backend::event::{since_epoch, Event};
use crate::backend::kind::Kind;
use crate::backend::media::Media;
use crate::backend::model::{Row, State};
use crate::backend::attachment::clear;
use crate::storage::media::{keep, save};
use crate::utils;

macro_rules! fill {
    ($message:expr, $up:expr, $mime:expr, $caption:expr) => {
        $message.url = Some($up.url);
        $message.direct_path = Some($up.direct_path);
        $message.media_key = Some($up.media_key.to_vec());
        $message.file_enc_sha256 = Some($up.file_enc_sha256.to_vec());
        $message.file_sha256 = Some($up.file_sha256.to_vec());
        $message.file_length = Some($up.file_length);
        $message.media_key_timestamp = Some($up.media_key_timestamp);
        $message.mimetype = Some($mime);
        $message.caption = $caption;
    };
}

fn kind_of(mime: &str) -> (Kind, MediaType) {
    match mime.split('/').next() {
        Some("image") => (Kind::Image, MediaType::Image),
        Some("video") => (Kind::Video, MediaType::Video),
        _ => (Kind::Document, MediaType::Document),
    }
}

fn preview(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let Ok(image) = image::load_from_memory(bytes) else { return (0, 0, Vec::new()) };
    let mut thumb = Cursor::new(Vec::new());
    image.thumbnail(100, 100).into_rgb8().write_to(&mut thumb, ImageFormat::Jpeg).ok();
    (image.width(), image.height(), thumb.into_inner())
}

fn message(kind: Kind, up: UploadResponse, mime: String, name: String, caption: String, (w, h, thumb): (u32, u32, Vec<u8>)) -> wa::Message {
    let caption = Some(caption).filter(|c| !c.is_empty());
    let mut message = wa::Message::default();
    match kind {
        Kind::Image => {
            let mut image = wa::message::ImageMessage::default();
            fill!(image, up, mime, caption);
            image.width = Some(w);
            image.height = Some(h);
            image.jpeg_thumbnail = Some(thumb).filter(|t| !t.is_empty());
            message.image_message = MessageField::some(image);
        }
        Kind::Video => {
            let mut video = wa::message::VideoMessage::default();
            fill!(video, up, mime, caption);
            message.video_message = MessageField::some(video);
        }
        _ => {
            let mut file = wa::message::DocumentMessage::default();
            fill!(file, up, mime, caption);
            file.file_name = Some(name);
            message.document_message = MessageField::some(file);
        }
    }
    message
}

pub async fn deliver(client: &Client, chat: String, path: String, caption: String, id: String) {
    let Ok(bytes) = tokio::fs::read(&path).await else { return log::error!("send: cannot read {path}") };
    clear(&path);
    let (name, mime, hash) = (utils::file_name(&path), utils::mime(&path), utils::hex(&Sha256::digest(&bytes)));
    let (kind, upload) = kind_of(&mime);
    let sight = if kind == Kind::Image { preview(&bytes) } else { (0, 0, Vec::new()) };
    let media = Media { name: name.clone(), size: bytes.len() as u64, mime: mime.clone(), hash: hash.clone(), w: sight.0, h: sight.1, ..Media::default() };
    match kind {
        Kind::Image => save(&hash, &bytes).map(drop),
        Kind::Document => keep(&hash, &name, &bytes).map(drop),
        _ => None,
    };
    let text = if kind == Kind::Video { format!("[{kind}]") } else { caption.clone() };
    let row = Row { mine: true, kind, text, id: id.clone(), ts: since_epoch().as_secs(), media: kind.attached().then_some(media), state: State::Pending, ..Row::default() };
    publish(Event::Message { chat: chat.clone(), name: String::new(), row });
    let (Ok(to), Ok(message_id)) = (chat.parse::<Jid>(), MessageId::new(&id)) else { return log::error!("send: bad jid {chat} or id {id}") };
    let sent = match client.upload(bytes, upload, UploadOptions::default()).await {
        Ok(up) => client.send(SendRequest::new(&to, message(kind, up, mime, name, caption, sight)).with_options(SendOptions::default().with_message_id(message_id))).await.map(|_| ()).map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    };
    match sent {
        Ok(()) => status(&chat, &id, State::Sent),
        Err(e) => log::error!("send file to {to} failed: {e}"),
    }
}
