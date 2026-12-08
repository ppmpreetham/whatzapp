use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use wacore::proto_helpers::build_reaction_message;
use whatsapp_rust::prelude::*;
use whatsapp_rust::{Freshness, IqError};

use super::{file, group};
use super::react::apply;
use super::receipts::status;
use crate::backend::card::{self, Card};
use crate::backend::event::{emit, since_epoch, Event};
use crate::backend::kind::Kind;
use crate::backend::model::{Row, State, EVERYONE, ME};
use crate::backend::quote::Quote;
use crate::storage::messages::{self, PAGE};
use crate::utils::is_group;

static BUSY: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
static ASKED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

fn context(client: &Client, quote: &Quote) -> wa::ContextInfo {
    let from = if quote.from == ME { client.pn().map(|me| me.to_non_ad().to_string()) } else { Some(quote.from.clone()) };
    let mut ctx = wa::ContextInfo::default();
    ctx.stanza_id = Some(quote.id.clone());
    ctx.participant = from;
    ctx.quoted_message = wa::Message::text(quote.text.as_str()).into();
    ctx
}

pub async fn enqueue(client: &Arc<Client>, chat: String, kind: Kind, text: String, id: String, quote: Option<Quote>, mentions: Vec<String>) {
    let row = Row { kind, quote, mentions, ..Row::sending(id, text) };
    messages::save(&mut [Event::Message { chat, name: String::new(), row }]);
    drain(client).await;
}

pub enum Fault {
    Wait(String),
    Fail(String),
}

impl Fault {
    pub fn new(client: &Client, transient: bool, why: String) -> Self {
        if transient || !client.is_logged_in() { Self::Wait(why) } else { Self::Fail(why) }
    }
}

fn people(text: &str) -> wa::Message {
    let cards = card::split(text);
    let title = card::title(&cards);
    let make = |c: Card| {
        let mut one = wa::message::ContactMessage::default();
        one.display_name = Some(c.name);
        one.vcard = Some(c.vcard);
        one
    };
    let mut message = wa::Message::default();
    if let [_] = cards.as_slice() {
        message.contact_message = MessageField::some(cards.into_iter().map(make).next().unwrap_or_default());
    } else {
        let mut all = wa::message::ContactsArrayMessage::default();
        all.display_name = Some(title);
        all.contacts = cards.into_iter().map(make).collect();
        message.contacts_array_message = MessageField::some(all);
    }
    message
}

fn words(client: &Client, quote: Option<Quote>, mentions: Vec<String>, text: String) -> wa::Message {
    let everyone = mentions.iter().any(|m| m == EVERYONE);
    let tagged = quote.as_ref().map(|q| context(client, q)).or_else(|| (!mentions.is_empty()).then(wa::ContextInfo::default)).map(|mut ctx| {
        ctx.mentioned_jid = mentions.into_iter().filter(|m| m != EVERYONE).collect();
        ctx.non_jid_mentions = everyone.then_some(1);
        ctx
    });
    tagged.map_or_else(|| wa::Message::text(text.as_str()), |ctx| wa::Message::text_with_context(text.as_str(), ctx))
}

async fn transmit(client: &Client, chat: &str, row: Row) -> Result<(), Fault> {
    let (Ok(to), Ok(message_id)) = (chat.parse::<Jid>(), MessageId::new(&row.id)) else { return Err(Fault::Fail("bad jid or id".into())) };
    let message = match row.kind {
        Kind::Text => words(client, row.quote, row.mentions, row.text),
        Kind::Contact => people(&row.text),
        kind => file::body(client, kind, row.text, row.media.unwrap_or_default()).await?,
    };
    let attempt = |message: wa::Message, fresh: Freshness| {
        let options = SendOptions::default().with_message_id(message_id.clone()).with_group_metadata_freshness(fresh).with_device_freshness(fresh);
        client.send(SendRequest::new(&to, message).with_options(options))
    };
    let mut sent = attempt(message.clone(), Freshness::default()).await;
    if matches!(&sent, Err(e) if !offline(e)) {
        sent = attempt(message, Freshness::Refresh).await;
    }
    let result = sent.map(drop).map_err(|e| Fault::new(client, offline(&e), format!("{e} | {e:?}")));
    if matches!(result, Err(Fault::Fail(_))) && is_group(chat) {
        group::diagnose(client, &to).await;
    }
    result
}

fn offline(error: &SendError) -> bool {
    match error {
        SendError::Client(_) | SendError::NotLoggedIn => true,
        SendError::Iq(IqError::Timeout | IqError::NotConnected | IqError::Socket(_) | IqError::Disconnected(_) | IqError::InternalChannelClosed | IqError::ClientState(_)) => true,
        SendError::Iq(IqError::ServerError { code, .. }) => *code >= 500,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_connection_trouble_waits() {
        assert!(offline(&SendError::NotLoggedIn));
        assert!(offline(&SendError::Iq(IqError::Timeout)));
        assert!(offline(&SendError::Iq(IqError::NotConnected)));
        assert!(!offline(&SendError::InvalidRequest("bad".into())));
        assert!(!offline(&SendError::Iq(IqError::UnexpectedResponseType { got: None })));
    }
}

struct Turn(String);

impl Turn {
    fn take(chat: &str) -> Option<Self> {
        BUSY.lock().ok()?.insert(chat.into()).then(|| Self(chat.into()))
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        if let Ok(mut busy) = BUSY.lock() {
            busy.remove(&self.0);
        }
    }
}

pub async fn drain(client: &Arc<Client>) {
    for chat in messages::waiting() {
        tokio::spawn(line(Arc::clone(client), chat));
    }
}

async fn line(client: Arc<Client>, chat: String) {
    let Some(_turn) = Turn::take(&chat) else { return };
    while let Some(row) = messages::unsent(&chat) {
        let id = row.id.clone();
        match transmit(&client, &chat, row).await {
            Ok(()) => status(&chat, &id, State::Sent),
            Err(Fault::Wait(why)) => return log::warn!("send to {chat} waits: {why}"),
            Err(Fault::Fail(why)) => {
                log::error!("send to {chat} failed: {why}");
                status(&chat, &id, State::Failed);
            }
        }
    }
}

pub async fn resend(client: &Arc<Client>, chat: &str, id: &str) {
    status(chat, id, State::Sending);
    drain(client).await;
}

pub async fn react(client: &Client, chat: String, id: String, mine: bool, emoji: String) {
    let Ok(to) = chat.parse::<Jid>() else { return };
    let mut key = wa::MessageKey::default();
    key.remote_jid = Some(chat.clone());
    key.from_me = Some(mine);
    key.id = Some(id.clone());
    let now = since_epoch().as_millis() as i64;
    let emoji = if messages::reacted(&chat, &id).is_some_and(|own| own == emoji) { String::new() } else { emoji };
    match client.send(SendRequest::new(&to, build_reaction_message(key, emoji.as_str(), now))).await {
        Ok(_) => apply(Event::Reaction { chat, id, by: ME.into(), emoji }),
        Err(e) => log::error!("react in {to} failed: {e}"),
    }
}

pub fn reach(chat: String, id: &str, loaded: usize) {
    if let Some(at) = messages::position(&chat, id).filter(|at| *at >= loaded) {
        emit(Event::Older { rows: messages::before(&chat, loaded, at + 1 - loaded), chat, loaded });
    }
}

pub async fn older(client: &Arc<Client>, chat: String, loaded: usize) {
    let rows = messages::before(&chat, loaded, PAGE as usize);
    if rows.is_empty() {
        let first = messages::oldest(&chat).filter(|(_, _, ts)| ASKED.lock().is_ok_and(|mut asked| asked.insert(format!("{chat}:{ts}"))));
        if let (Some((id, mine, ts)), Ok(jid)) = (first, chat.parse::<Jid>()) {
            client.fetch_message_history(&jid, &id, mine, ts as i64, PAGE as i32).await.ok();
        }
    } else {
        emit(Event::Older { chat, rows, loaded });
    }
}
