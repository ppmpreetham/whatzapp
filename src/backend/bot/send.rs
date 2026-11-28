use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use whatsapp_rust::prelude::*;

use super::receipts::status;
use crate::backend::event::{emit, Event};
use crate::backend::model::{Row, State};
use crate::storage::messages::{self, PAGE};

static ASKED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

pub async fn deliver(client: &Client, chat: String, text: String, id: String) {
    log::info!("sending to {chat}");
    let (Ok(to), Ok(message_id)) = (chat.parse::<Jid>(), MessageId::new(&id)) else { return log::error!("send: bad jid {chat} or id {id}") };
    let request = SendRequest::new(&to, wa::Message::text(text.as_str())).with_options(SendOptions::default().with_message_id(message_id));
    let row = Row { mine: true, text, id: id.clone(), ts: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs(), pin: false, media: None, state: State::None };
    messages::save(&mut [Event::Message { chat: chat.clone(), name: String::new(), row }]);
    match client.send(request).await {
        Ok(_) => {
            log::info!("sent to {to}");
            status(&chat, &id, State::Sent);
        }
        Err(e) => log::error!("send to {to} failed: {e}"),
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
