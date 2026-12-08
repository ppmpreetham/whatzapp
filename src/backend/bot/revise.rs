use whatsapp_rust::prelude::*;
use whatsapp_rust::send::RevokeType;

use super::publish;
use crate::backend::event::Event;
use crate::storage::messages::{self, Stored};

fn target<'a>(to: &'a Jid, id: &str, sender: Option<&'a Jid>, mine: bool) -> Option<MessageRef<'a>> {
    MessageRef::new(to, MessageId::new(id).ok()?, sender, mine).ok()
}

pub fn revision(message: &wa::Message, chat: &str) -> Option<Event> {
    let protocol = message.protocol_message.as_option()?;
    let (chat, id) = (chat.to_string(), protocol.key.as_option()?.id.clone()?);
    match protocol.r#type? {
        wa::message::protocol_message::Type::Revoke => Some(Event::Deleted { chat, id, everyone: true }),
        wa::message::protocol_message::Type::MessageEdit => Some(Event::Edited { chat, id, text: protocol.edited_message.as_option()?.text_content()?.to_string() }),
        _ => None,
    }
}

pub async fn edit(client: &Client, chat: String, id: String, text: String) {
    let Ok(to) = chat.parse::<Jid>() else { return };
    let Some(original) = target(&to, &id, None, true) else { return };
    let mut body = wa::Message::default();
    body.conversation = Some(text.clone());
    match client.edit_message(EditRequest::new(original, body)).await {
        Ok(_) => publish(Event::Edited { chat, id, text }),
        Err(e) => log::error!("edit {id} failed: {e}"),
    }
}

pub fn cancel(chat: String, id: String) {
    publish(Event::Deleted { chat, id, everyone: false });
}

pub async fn delete(client: &Client, chat: String, id: String, everyone: bool) {
    let (Ok(to), Some(Stored { mine, who: from, .. })) = (chat.parse::<Jid>(), messages::stored(&chat, &id)) else { return };
    let sender = from.parse::<Jid>().ok();
    let done = if everyone {
        client.revoke_message_raw(to.clone(), id.clone(), RevokeType::Sender).await.map(drop).map_err(|e| e.to_string())
    } else {
        let Some(original) = target(&to, &id, sender.as_ref(), mine) else { return };
        client.chat_actions().delete_message_for_me(&original, false, None).await.map_err(|e| e.to_string())
    };
    match done {
        Ok(()) => publish(Event::Deleted { chat, id, everyone }),
        Err(e) => log::error!("delete {id} failed: {e}"),
    }
}
