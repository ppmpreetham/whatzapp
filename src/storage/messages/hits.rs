
use rusqlite::params;

use crate::storage::db::{chats, Db};

fn terms(query: &str) -> String {
    query.split_whitespace().map(|t| format!("\"{}\"*", t.replace('"', ""))).collect::<Vec<_>>().join(" ")
}

const FIND: &str = "SELECT m.id FROM fts JOIN messages m ON m.chat = ?1 AND m.seq = fts.rowid - ?2 WHERE fts MATCH ?3 AND fts.rowid > ?2 AND fts.rowid < ?2 + 4294967296 AND m.id <> '' ORDER BY m.ts DESC, m.seq DESC";

pub fn hits(jid: &str, query: &str) -> Vec<String> {
    let find = |db: Db| {
        let chat: i64 = db.query_row("SELECT id FROM chats WHERE jid = ?1", [jid], |r| r.get(0))?;
        let mut found = db.prepare(FIND)?;
        found.query_map(params![chat, chat << 32, terms(query)], |r| r.get(0))?.collect()
    };
    chats().and_then(find).unwrap_or_default()
}
