use sha2::{Digest, Sha256};
use whatsapp_rust::prelude::*;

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
    let hash = if thumb.is_empty() { String::new() } else { Sha256::digest(&thumb).iter().map(|b| format!("{b:02x}")).collect() };
    Some(Link { url: found.matched_text.clone().unwrap_or_default(), title, desc: found.description.clone().unwrap_or_default(), hash, thumb })
}
