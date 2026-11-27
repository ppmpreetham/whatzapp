use whatsapp_rust::http::HttpRequest;
use whatsapp_rust::prelude::*;
use whatsapp_rust::wacore_binary::JidExt;
use whatsapp_rust::{ProfilePictureRequest, ProfilePictureTarget, ProfilePictureType};

use super::event::{emit, Event};
use crate::storage::avatars;

pub async fn fetch(client: &Client, chat: String) {
    let known = avatars::find(&chat);
    let path = match known {
        None if !avatars::missed(&chat) => download(client, &chat).await,
        known => known,
    };
    if let Some(path) = path {
        emit(Event::Avatar { chat, path });
    }
}

async fn download(client: &Client, chat: &str) -> Option<String> {
    let jid: Jid = chat.parse().ok()?;
    let target = if jid.is_group() { ProfilePictureTarget::Group(&jid) } else { ProfilePictureTarget::Contact(&jid) };
    let lookup = client.pictures().lookup(ProfilePictureRequest::new(target, ProfilePictureType::Preview)).await.ok()?;
    let Some(picture) = lookup.found() else {
        avatars::miss(chat);
        return None;
    };
    let response = client.http_client().execute(HttpRequest::get(picture.url.clone())).await.ok()?;
    avatars::save(chat, &picture.id, &response.body)
}
