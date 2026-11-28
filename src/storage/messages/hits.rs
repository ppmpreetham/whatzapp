use std::collections::HashSet;

use rusqlite::{params, Connection};

use crate::storage::db::chats;

fn terms(query: &str) -> String {
    query.split_whitespace().map(|t| format!("\"{}\"*", t.replace('"', ""))).collect::<Vec<_>>().join(" ")
}

pub fn hits(jid: &str, query: &str) -> Vec<usize> {
    let find = |db: Connection| {
        let chat: i64 = db.query_row("SELECT id FROM chats WHERE jid = ?1", [jid], |r| r.get(0))?;
        let base = chat << 32;
        let mut found = db.prepare("SELECT rowid - ?1 FROM fts WHERE fts MATCH ?2 AND rowid > ?1 AND rowid < ?3")?;
        let seqs = found.query_map(params![base, terms(query), base + (1 << 32)], |r| r.get(0))?.collect::<rusqlite::Result<HashSet<i64>>>()?;
        let mut all = db.prepare("SELECT seq FROM messages WHERE chat = ?1 ORDER BY ts DESC, seq DESC")?;
        let newest = all.query_map([chat], |r| r.get::<_, i64>(0))?.collect::<rusqlite::Result<Vec<i64>>>()?;
        Ok(newest.iter().enumerate().filter(|(_, seq)| seqs.contains(seq)).map(|(at, _)| at).collect())
    };
    chats().and_then(find).unwrap_or_default()
}
