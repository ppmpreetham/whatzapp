use std::collections::BTreeSet;
use std::sync::Mutex;

use whatsapp_rust::prelude::*;
use whatsapp_rust::wacore_binary::JidExt;

use crate::backend::event::{emit, Event};
use crate::backend::model::Member;

const OPEN: usize = 32;

static ASKED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

pub async fn diagnose(client: &Client, jid: &Jid) {
    let meta = match client.groups().fetch_metadata(jid).await {
        Ok(meta) => meta,
        Err(e) => return log::warn!("group {jid}: cannot read its info: {e}"),
    };
    let ours = [client.pn(), client.lid()].into_iter().flatten().map(|j| j.to_non_ad()).collect::<Vec<_>>();
    let mine = meta.participants.iter().find(|p| [Some(&p.jid), p.phone_number.as_ref(), p.lid.as_ref()].into_iter().flatten().any(|j| ours.contains(&j.to_non_ad())));
    let role = match mine {
        None => "NOT a member",
        Some(p) if p.is_admin() => "an admin",
        Some(_) => "a member",
    };
    log::warn!("group {jid}: {} members, you are {role}, announcement-only={}, locked={}, parent={}, addressing={:?}", meta.participants.len(), meta.is_announcement, meta.is_locked, meta.is_parent_group, meta.addressing_mode);
}

pub async fn members(client: &Client, chat: String, fresh: bool) {
    let asked = ASKED.lock().is_ok_and(|mut asked| asked.insert(chat.clone()));
    let Ok(jid) = chat.parse::<Jid>() else { return };
    if !(asked || fresh) || !jid.is_group() {
        return;
    }
    let Ok(meta) = client.groups().fetch_metadata(&jid).await else {
        let _ = ASKED.lock().is_ok_and(|mut asked| asked.remove(&chat));
        return;
    };
    let ours: Vec<Jid> = [client.pn(), client.lid()].into_iter().flatten().map(|j| j.to_non_ad()).collect();
    let roster: Vec<Member> = meta
        .participants
        .iter()
        .map(|p| {
            let jid = p.phone_number.as_ref().unwrap_or(&p.jid).to_non_ad().to_string();
            let details = p.details.as_deref();
            Member { me: [Some(&p.jid), p.phone_number.as_ref(), p.lid.as_ref()].into_iter().flatten().any(|j| ours.contains(&j.to_non_ad())), admin: p.is_admin(), name: details.and_then(|d| d.display_name.as_deref()).unwrap_or_default().into(), label: details.and_then(|d| d.participant_label.as_deref()).unwrap_or_default().into(), jid }
        })
        .collect();
    let everyone = roster.iter().any(|m| m.me && m.admin) || roster.len() <= OPEN;
    emit(Event::Members { chat, roster, everyone });
}
