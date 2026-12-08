use wacore::types::presence::ReceiptType;
use whatsapp_rust::prelude::*;
use whatsapp_rust::types::events::Event as Wa;

use super::identity::canon;
use super::publish;
use crate::backend::event::{since_epoch, Event};
use crate::backend::model::State;
use crate::utils;

pub fn status(chat: &str, id: &str, state: State) {
    stamped(chat, id, state, since_epoch().as_secs());
}

fn stamped(chat: &str, id: &str, state: State, at: u64) {
    publish(Event::Status { chat: chat.into(), id: id.into(), state, at });
}

pub async fn receipt(event: &Wa, client: &Client) {
    let Wa::Receipt(r) = event else { return };
    let state = match r.r#type {
        ReceiptType::Delivered => State::Delivered,
        ReceiptType::Read => State::Read,
        _ => return,
    };
    let chat = canon(client, &r.source.chat.to_string()).await;
    let at = r.timestamp.timestamp() as u64;
    if utils::is_group(&chat) {
        let who = canon(client, &r.source.sender.to_non_ad().to_string()).await;
        r.message_ids.iter().for_each(|id| {
            if state == State::Read {
                publish(Event::Seen { chat: chat.clone(), id: id.to_string(), who: who.clone() });
            }
            stamped(&chat, id.as_ref(), State::Delivered, at);
        });
        return;
    }
    r.message_ids.iter().for_each(|id| stamped(&chat, id.as_ref(), state, at));
}

pub async fn marks(event: &Wa, client: &Client) {
    let (jid, unread, archived, pinned, muted) = match event {
        Wa::ArchiveUpdate(u) => (&u.jid, None, Some(u.action.archived.unwrap_or(true)), None, None),
        Wa::MarkChatAsReadUpdate(u) => (&u.jid, Some(u32::from(!u.action.read.unwrap_or(true))), None, None, None),
        Wa::PinUpdate(u) => (&u.jid, None, None, Some(u.action.pinned.unwrap_or(false)), None),
        Wa::MuteUpdate(u) => (&u.jid, None, None, None, Some(u.action.muted.unwrap_or(false))),
        _ => return,
    };
    publish(Event::Chat { chat: canon(client, &jid.to_string()).await, unread, archived, pinned, muted });
}
