use std::sync::atomic::{AtomicBool, Ordering};

use whatsapp_rust::prelude::*;
use whatsapp_rust::types::events::Event as Wa;
use whatsapp_rust::{AppStateResyncMode, WAPatchName};

use super::identity::canon;
use super::publish;
use crate::backend::event::Event;

static RUNNING: AtomicBool = AtomicBool::new(false);

pub async fn resync(client: &Client) {
    if !RUNNING.swap(true, Ordering::SeqCst) {
        if let Err(e) = client.resync_app_state([WAPatchName::CriticalUnblockLow, WAPatchName::Regular, WAPatchName::RegularLow], AppStateResyncMode::Snapshot).await {
            log::warn!("contacts resync: {e:?}");
        }
        RUNNING.store(false, Ordering::SeqCst);
    }
}

pub async fn contact(event: &Wa, client: &Client) {
    let Wa::ContactUpdate(c) = event else { return };
    let name = c.action.full_name.as_deref().or(c.action.first_name.as_deref()).unwrap_or_default().trim();
    if !name.is_empty() {
        let explicit = c.action.pn_jid.clone().filter(|pn| pn.ends_with("@s.whatsapp.net"));
        let chat = match explicit {
            Some(pn) => pn,
            None => canon(client, &c.jid.to_string()).await,
        };
        log::debug!("contact {} pn={:?} lid={:?} name={name} -> {chat}", c.jid, c.action.pn_jid, c.action.lid_jid);
        if chat.ends_with("@lid") {
            log::warn!("contact {name} left under {chat}");
        }
        publish(Event::Name { chat, name: name.into(), saved: true });
    }
}
