use whatsapp_rust::prelude::*;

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
