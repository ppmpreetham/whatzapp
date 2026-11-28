use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use wacore::proto_helpers::build_reaction_message;
use whatsapp_rust::prelude::*;

use super::react::apply;
use super::receipts::status;
use crate::backend::event::{emit, Event};
use crate::backend::model::{Row, State};
use crate::storage::messages::{self, PAGE};

static ASKED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

pub async fn deliver(client: &Client, chat: String, text: String, id: String) {
    log::info!("sending to {chat}");
    let (Ok(to), Ok(message_id)) = (chat.parse::<Jid>(), MessageId::new(&id)) else { return log::error!("send: bad jid {chat} or id {id}") };
    let request = SendRequest::new(&to, wa::Message::text(text.as_str())).with_options(SendOptions::default().with_message_id(message_id));
    let row = Row { mine: true, text, id: id.clone(), ts: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs(), pin: false, media: None, state: State::None, ..Row::default() };
    messages::save(&mut [Event::Message { chat: chat.clone(), name: String::new(), row }]);
    match client.send(request).await {
        Ok(_) => {
            log::info!("sent to {to}");
            status(&chat, &id, State::Sent);
        }
        Err(e) => log::error!("send to {to} failed: {e}"),
    }
}

pub async fn react(client: &Client, chat: String, id: String, mine: bool, emoji: String) {
    let Ok(to) = chat.parse::<Jid>() else { return };
    let mut key = wa::MessageKey::default();
    key.remote_jid = Some(chat.clone());
    key.from_me = Some(mine);
    key.id = Some(id.clone());
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
    let emoji = if messages::reacted(&chat, &id).is_some_and(|own| own == emoji) { String::new() } else { emoji };
    match client.send(SendRequest::new(&to, build_reaction_message(key, emoji.as_str(), now))).await {
        Ok(_) => apply(Event::Reaction { chat, id, by: "me".into(), emoji }),
        Err(e) => log::error!("react in {to} failed: {e}"),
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
