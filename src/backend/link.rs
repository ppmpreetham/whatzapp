use sha2::{Digest, Sha256};
use whatsapp_rust::download::{DownloadLimits, DownloadParams, MediaType};
use whatsapp_rust::prelude::*;

use crate::utils;

pub struct Link {
    pub url: String,
    pub title: String,
    pub desc: String,
    pub hash: String,
    pub thumb: Vec<u8>,
}

pub fn preview(message: &wa::Message) -> Option<Link> {
    let found = message.extended_text_message.as_option()?;
    let title = found.title.clone().filter(|t| !t.is_empty())?;
    let thumb = found.jpeg_thumbnail.clone().unwrap_or_default();
    let hash = if thumb.is_empty() { String::new() } else { utils::hex(&Sha256::digest(&thumb)) };
    Some(Link { url: found.matched_text.clone().unwrap_or_default(), title, desc: found.description.clone().unwrap_or_default(), hash, thumb })
}

pub async fn sharpen(client: &Client, message: &wa::Message, link: &mut Link) {
    let Some(found) = message.extended_text_message.as_option() else { return };
    let (Some(path), Some(key), Some(sha), Some(enc)) = (found.thumbnail_direct_path.as_deref(), found.media_key.as_deref(), found.thumbnail_sha256.as_deref(), found.thumbnail_enc_sha256.as_deref()) else { return };
    let Ok(params) = DownloadParams::encrypted(path, key, sha, enc, 0, MediaType::LinkThumbnail) else { return };
    match client.download(&params, DownloadLimits::default()).await {
        Ok(bytes) => {
            link.hash = utils::hex(&Sha256::digest(&bytes));
            link.thumb = bytes;
        }
        Err(e) => log::warn!("link thumbnail: {e}"),
    }
}
