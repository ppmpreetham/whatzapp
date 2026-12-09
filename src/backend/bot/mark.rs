use whatsapp_rust::prelude::*;

use whatsapp_rust::types::events::Event as Wa;

use super::identity::canon;
use super::publish;
use crate::backend::event::{Event, Mark};

pub async fn sync(event: &Wa, client: &Client) {
    if let Wa::LockChatUpdate(u) = event {
        publish(Event::Locked { chat: canon(client, &u.jid.to_string()).await, on: u.action.locked.unwrap_or(false) });
    }
}

pub async fn apply(client: &Client, chat: String, mark: Mark) {
    let Ok(jid) = chat.parse::<Jid>() else { return };
    let actions = client.chat_actions();
    if let Mark::Lock(on) = mark {
        if let Err(e) = if on { actions.lock_chat(&jid).await } else { actions.unlock_chat(&jid).await } {
            log::warn!("lock {chat}: {e}");
        }
        return;
    }
    let (done, unread, archived, pinned, muted) = match mark {
        Mark::Read(on) => (actions.mark_chat_as_read(&jid, on, None).await, Some(u32::from(!on)), None, None, None),
        Mark::Pin(on) => (if on { actions.pin_chat(&jid).await } else { actions.unpin_chat(&jid).await }, None, None, Some(on), None),
        Mark::Archive(on) => (if on { actions.archive_chat(&jid, None).await } else { actions.unarchive_chat(&jid, None).await }, None, Some(on), None, None),
        Mark::Lock(_) => return,
        Mark::Mute(on) => (if on { actions.mute_chat(&jid).await } else { actions.unmute_chat(&jid).await }, None, None, None, Some(on)),
    };
    match done {
        Ok(()) => publish(Event::Chat { chat, unread, archived, pinned, muted }),
        Err(e) => log::warn!("{mark:?} {chat}: {e}"),
    }
}
