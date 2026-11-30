use sha2::{Digest, Sha256};
use whatsapp_rust::download::MediaType;
use whatsapp_rust::prelude::*;
use whatsapp_rust::upload::UploadOptions;

use super::publish;
use super::receipts::status;
use crate::backend::event::{since_epoch, Event};
use crate::backend::kind::Kind;
use crate::backend::media::Media;
use crate::backend::model::{Row, State};
use crate::storage::media::keep;
use crate::utils;

pub async fn deliver(client: &Client, chat: String, path: String, caption: String, id: String) {
    let Ok(bytes) = tokio::fs::read(&path).await else { return log::error!("send: cannot read {path}") };
    let (name, mime, hash) = (utils::file_name(&path), utils::mime(&path), utils::hex(&Sha256::digest(&bytes)));
    let media = Media { name: name.clone(), size: bytes.len() as u64, mime: mime.clone(), hash: hash.clone(), ..Media::default() };
    keep(&hash, &name, &bytes);
    let row = Row { mine: true, kind: Kind::Document, text: caption.clone(), id: id.clone(), ts: since_epoch().as_secs(), media: Some(media), state: State::Pending, ..Row::default() };
    publish(Event::Message { chat: chat.clone(), name: String::new(), row });
    let (Ok(to), Ok(message_id)) = (chat.parse::<Jid>(), MessageId::new(&id)) else { return log::error!("send: bad jid {chat} or id {id}") };
    let sent = match client.upload(bytes, MediaType::Document, UploadOptions::default()).await {
        Ok(up) => {
            let mut file = wa::message::DocumentMessage::default();
            file.url = Some(up.url);
            file.direct_path = Some(up.direct_path);
            file.media_key = Some(up.media_key.to_vec());
            file.file_enc_sha256 = Some(up.file_enc_sha256.to_vec());
            file.file_sha256 = Some(up.file_sha256.to_vec());
            file.file_length = Some(up.file_length);
            file.media_key_timestamp = Some(up.media_key_timestamp);
            file.mimetype = Some(mime);
            file.file_name = Some(name);
            file.caption = Some(caption).filter(|c| !c.is_empty());
            let mut message = wa::Message::default();
            message.document_message = MessageField::some(file);
            client.send(SendRequest::new(&to, message).with_options(SendOptions::default().with_message_id(message_id))).await.map(|_| ()).map_err(|e| e.to_string())
        }
        Err(e) => Err(e.to_string()),
    };
    match sent {
        Ok(()) => status(&chat, &id, State::Sent),
        Err(e) => log::error!("send file to {to} failed: {e}"),
    }
}
