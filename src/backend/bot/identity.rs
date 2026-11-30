use whatsapp_rust::prelude::*;

use crate::backend::model::{Row, ME};
use crate::utils;

pub fn junk(chat: &str) -> bool {
    chat.ends_with("@broadcast") || chat.ends_with("@newsletter")
}

pub async fn canon(client: &Client, chat: &str) -> String {
    let mapped = match chat.parse::<Jid>() {
        Ok(jid) => client.get_lid_pn_entry(&jid).await.ok().flatten().filter(|_| jid.server.is_lid_family()),
        Err(_) => None,
    };
    mapped.map_or_else(|| chat.into(), |entry| format!("{}@s.whatsapp.net", entry.phone_number))
}

pub async fn normalize(client: &Client, row: &mut Row) {
    row.from = canon(client, &row.from).await;
    if let Some(quote) = &mut row.quote {
        let from = canon(client, &quote.from).await;
        quote.from = if client.pn().is_some_and(|me| me.to_non_ad().to_string() == from) { ME.into() } else { from };
    }
    let mut numbers = Vec::new();
    for r in utils::tags(&row.text) {
        let jid = canon(client, &format!("{}@lid", &row.text[r.start..r.end])).await;
        numbers.push(utils::user(&jid).into());
    }
    row.text = utils::retag(&row.text, numbers);
}
