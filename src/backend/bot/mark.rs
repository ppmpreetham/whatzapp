use whatsapp_rust::prelude::*;

use whatsapp_rust::types::events::Event as Wa;

use super::identity::canon;
use super::publish;
use crate::backend::event::{Event, Mark};
use crate::backend::model::Flags;

pub async fn sync(event: &Wa, client: &Client) {
    if let Wa::LockChatUpdate(u) = event {
        let (flags, mask) = Flags::LOCKED.pair(u.action.locked.unwrap_or(false));
        publish(Event::Chat { chat: canon(client, &u.jid.to_string()).await, unread: None, flags, mask });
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
    let (done, unread, (flags, mask)) = match mark {
        Mark::Read(on) => (actions.mark_chat_as_read(&jid, on, None).await, Some(u32::from(!on)), Flags::NONE),
        Mark::Pin(on) => (if on { actions.pin_chat(&jid).await } else { actions.unpin_chat(&jid).await }, None, Flags::PINNED.pair(on)),
        Mark::Archive(on) => (if on { actions.archive_chat(&jid, None).await } else { actions.unarchive_chat(&jid, None).await }, None, Flags::ARCHIVED.pair(on)),
        Mark::Lock(_) => return,
        Mark::Mute(on) => (if on { actions.mute_chat(&jid).await } else { actions.unmute_chat(&jid).await }, None, Flags::MUTED.pair(on)),
    };
    match done {
        Ok(()) => publish(Event::Chat { chat, unread, flags, mask }),
        Err(e) => log::warn!("{mark:?} {chat}: {e}"),
    }
}
