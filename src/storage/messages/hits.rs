use std::rc::Rc;

use rusqlite::{params, Connection};

use crate::storage::db::chats;

fn terms(query: &str) -> String {
    query.split_whitespace().map(|t| format!("\"{}\"*", t.replace('"', ""))).collect::<Vec<_>>().join(" ")
}

const FIND: &str = "SELECT m.id FROM fts JOIN messages m ON m.chat = ?1 AND m.seq = fts.rowid - ?2 WHERE fts MATCH ?3 AND fts.rowid > ?2 AND fts.rowid < ?2 + 4294967296 AND m.id <> '' ORDER BY m.ts DESC, m.seq DESC";

pub fn hits(jid: &str, query: &str) -> Vec<String> {
    let find = |db: Rc<Connection>| {
        let chat: i64 = db.query_row("SELECT id FROM chats WHERE jid = ?1", [jid], |r| r.get(0))?;
        let mut found = db.prepare(FIND)?;
        found.query_map(params![chat, chat << 32, terms(query)], |r| r.get(0))?.collect()
    };
    chats().and_then(find).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hits_come_back_newest_first_as_ids() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE messages(chat INTEGER, seq INTEGER, id TEXT, ts INTEGER, text TEXT); CREATE VIRTUAL TABLE fts USING fts5(text, content='', tokenize='unicode61 remove_diacritics 2');").unwrap();
        let rows: [(i64, &str, i64, &str); 6] = [(1, "a", 10, "hello world"), (2, "b", 30, "nothing"), (3, "c", 20, "hello again"), (4, "d", 40, "say hello"), (5, "", 50, "hello system"), (6, "f", 5, "other chat hello")];
        for (seq, id, ts, text) in rows {
            let chat: i64 = if seq == 6 { 4 } else { 3 };
            db.execute("INSERT INTO messages VALUES(?1, ?2, ?3, ?4, ?5)", params![chat, seq, id, ts, text]).unwrap();
            db.execute("INSERT INTO fts(rowid, text) VALUES(?1, ?2)", params![(chat << 32) + seq, text]).unwrap();
        }
        let mut found = db.prepare(FIND).unwrap();
        let ids: Vec<String> = found.query_map(params![3, 3i64 << 32, terms("hel")], |r| r.get(0)).unwrap().collect::<Result<_, _>>().unwrap();
        assert_eq!(ids, ["d", "c", "a"]);
    }
}
