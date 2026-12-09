use whatsapp_rust::prelude::*;
use whatsapp_rust::types::events::Event as Wa;
use whatsapp_rust::waproto::whatsapp::sync_action_value::label_edit_action::ListType;

use super::identity::canon;
use super::publish;
use crate::backend::event::{since_epoch, Event};

pub async fn sync(event: &Wa, client: &Client) {
    match event {
        Wa::LabelEditUpdate(u) => {
            log::info!("label {} type={:?} predefined={:?} deleted={:?}", u.label_id, u.action.r#type, u.action.predefined_id, u.action.deleted);
            if u.action.predefined_id.unwrap_or(0) == 0 && matches!(u.action.r#type, None | Some(ListType::CUSTOM)) {
                publish(Event::Label { id: u.label_id.clone(), name: u.action.name.clone().unwrap_or_default(), deleted: u.action.deleted.unwrap_or(false) });
            }
        }
        Wa::LabelAssociationUpdate(u) => {
            publish(Event::Tagged { label: u.label_id.clone(), chat: canon(client, &u.chat_jid.to_string()).await, on: u.action.labeled.unwrap_or(true) });
        }
        _ => {}
    }
}

pub async fn make(client: &Client, name: String) {
    let id = since_epoch().as_millis().to_string();
    match client.labels().create_label(&id, &name, 0).await {
        Ok(()) => publish(Event::Label { id, name, deleted: false }),
        Err(e) => log::warn!("label {name}: {e}"),
    }
}

pub async fn tag(client: &Client, chat: String, label: String, on: bool) {
    let Ok(jid) = chat.parse::<Jid>() else { return };
    let labels = client.labels();
    let done = if on { labels.add_chat_label(&label, &jid).await } else { labels.remove_chat_label(&label, &jid).await };
    match done {
        Ok(()) => publish(Event::Tagged { label, chat, on }),
        Err(e) => log::warn!("tag {label}: {e}"),
    }
}
