use whatsapp_rust::prelude::*;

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
        if self.text.is_empty() { self.kind.to_string() } else { self.text.lines().next().unwrap_or_default().to_string() }
    }
}

pub fn quote(m: &wa::Message) -> Option<Quote> {
    let ctx = m.get_base_message().context_info()?;
    let (kind, text, media) = content(ctx.quoted_message.as_option()?)?;
    Some(Quote { id: ctx.stanza_id.clone()?, from: ctx.participant.clone().unwrap_or_default(), kind, text, media })
}
