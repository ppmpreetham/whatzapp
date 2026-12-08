use std::rc::Rc;

use rusqlite::{params, Connection};

use super::db::chats;

pub fn keep(key: [&str; 3], notification: &[u8]) -> rusqlite::Result<()> {
    chats()?.execute("INSERT OR REPLACE INTO pending_sync(chat, sender, id, notification) VALUES(?1, ?2, ?3, ?4)", params![key[0], key[1], key[2], notification]).map(drop)
}

pub fn done(key: [&str; 3]) -> rusqlite::Result<()> {
    chats()?.execute("DELETE FROM pending_sync WHERE chat = ?1 AND sender = ?2 AND id = ?3", key).map(drop)
}

pub fn waiting() -> Vec<([String; 3], Vec<u8>)> {
    let all = |db: Rc<Connection>| {
        let mut rows = db.prepare("SELECT chat, sender, id, notification FROM pending_sync")?;
        rows.query_map([], |r| Ok(([r.get(0)?, r.get(1)?, r.get(2)?], r.get(3)?)))?.collect()
    };
    chats().and_then(all).unwrap_or_default()
}
