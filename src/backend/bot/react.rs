use std::collections::BTreeSet;

use whatsapp_rust::prelude::*;

use crate::backend::event::{emit, Event};
use crate::backend::model::ME;
use crate::storage::messages;

pub fn who(key: Option<&wa::MessageKey>) -> String {
    match key {
        Some(k) if !k.from_me.unwrap_or(false) => k.participant.clone().or_else(|| k.remote_jid.clone()).unwrap_or_default(),
        _ => ME.into(),
    }
}

pub fn reaction(message: &wa::Message, chat: &str, by: &str) -> Option<Event> {
    let r = message.reaction_message.as_option()?;
    Some(Event::Reaction { chat: chat.into(), id: r.key.as_option()?.id.clone()?, by: by.into(), emoji: r.text.clone().unwrap_or_default() })
}

pub fn listed(info: &wa::WebMessageInfo, chat: &str) -> Vec<Event> {
    let id = info.key.as_option().and_then(|k| k.id.clone()).unwrap_or_default();
    info.reactions.iter().map(|r| Event::Reaction { chat: chat.into(), id: id.clone(), by: who(r.key.as_option()), emoji: r.text.clone().unwrap_or_default() }).collect()
}

pub fn apply(event: Event) {
    let mut events = [event];
    messages::save(&mut events);
    tallies(&events);
}

pub fn tallies(events: &[Event]) {
    let touched: BTreeSet<(&str, &str)> = events.iter().filter_map(|e| if let Event::Reaction { chat, id, .. } = e { Some((chat.as_str(), id.as_str())) } else { None }).collect();
    touched.into_iter().for_each(|(chat, id)| emit(Event::Tally { chat: chat.into(), id: id.into(), counts: messages::tally(chat, id) }));
}
