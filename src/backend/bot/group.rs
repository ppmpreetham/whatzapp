use std::collections::BTreeSet;
use std::sync::Mutex;

use whatsapp_rust::prelude::*;
use whatsapp_rust::wacore_binary::JidExt;

use crate::backend::event::{emit, Event};

const OPEN: usize = 32;

static ASKED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

pub async fn members(client: &Client, chat: String) {
    let asked = ASKED.lock().is_ok_and(|mut asked| asked.insert(chat.clone()));
    let Ok(jid) = chat.parse::<Jid>() else { return };
    if !asked || !jid.is_group() {
        return;
    }
    let Ok(meta) = client.groups().fetch_metadata(&jid).await else {
        let _ = ASKED.lock().is_ok_and(|mut asked| asked.remove(&chat));
        return;
    };
    let me = client.pn().map(|me| me.to_non_ad().to_string());
    let jids: Vec<String> = meta.participants.iter().map(|p| p.phone_number.as_ref().unwrap_or(&p.jid).to_non_ad().to_string()).collect();
    let admin = meta.participants.iter().zip(&jids).any(|(p, id)| Some(id) == me.as_ref() && p.is_admin());
    emit(Event::Members { chat, everyone: admin || jids.len() <= OPEN, jids });
}
