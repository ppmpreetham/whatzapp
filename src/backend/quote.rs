use whatsapp_rust::prelude::*;

use super::card;
use super::kind::Kind;
use super::media::{content, Media};

#[derive(Clone)]
pub struct Quote {
    pub id: String,
    pub from: String,
    pub kind: Kind,
    pub text: String,
    pub media: Option<Media>,
}

impl Quote {
    pub fn line(&self) -> String {
        match (self.kind, self.text.is_empty()) {
            (_, true) => self.kind.to_string(),
            (Kind::Contact, _) => card::title(&card::split(&self.text)),
            _ => self.text.lines().next().unwrap_or_default().to_string(),
        }
    }
}

pub fn quote(m: &wa::Message) -> Option<Quote> {
    let ctx = m.get_base_message().context_info()?;
    let (kind, text, media) = content(ctx.quoted_message.as_option()?)?;
    Some(Quote { id: ctx.stanza_id.clone()?, from: ctx.participant.clone().unwrap_or_default(), kind, text, media })
}
