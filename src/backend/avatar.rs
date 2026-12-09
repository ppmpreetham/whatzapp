use whatsapp_rust::http::HttpRequest;
use whatsapp_rust::prelude::*;
use whatsapp_rust::wacore_binary::JidExt;
use whatsapp_rust::{ProfilePictureRequest, ProfilePictureTarget, ProfilePictureType};

use super::event::{emit, Event};
use super::model::ME;
use crate::storage::avatars;

static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const PACE: std::time::Duration = std::time::Duration::from_millis(250);

pub async fn fetch(client: &Client, chat: String) {
    let _turn = TURN.lock().await;
    if let Some(path) = resolve(client, &chat).await {
        emit(Event::Avatar { chat, path });
    }
}

pub async fn mine(client: &Client) {
    let Some(me) = client.pn().map(|jid| jid.to_non_ad().to_string()) else { return };
    let found = match avatars::find(&me) {
        Some(path) => Some(path),
        None => download(client, &me).await,
    };
    if let Some(path) = found {
        avatars::alias(ME, &path);
        emit(Event::Me(path));
    }
}

async fn resolve(client: &Client, chat: &str) -> Option<String> {
    let known = avatars::find(chat);
    if known.is_none() && !avatars::missed(chat) {
        let found = download(client, chat).await;
        tokio::time::sleep(PACE).await;
        found
    } else {
        known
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
