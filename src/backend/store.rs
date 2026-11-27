use rusqlite::{params, Connection};
use whatsapp_rust::prelude::*;

use super::event::{Event, Row, State};

const DB: &str = "whatsapp.db";
const CHATS: &str = "whatsapp.chats.db";
const RECENT: u32 = 100;
pub const PAGE: u32 = 50;

const SCHEMA: &str = "
PRAGMA journal_mode=WAL;
PRAGMA synchronous=NORMAL;
CREATE TABLE IF NOT EXISTS chats(id INTEGER PRIMARY KEY, jid TEXT UNIQUE NOT NULL, name TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS messages(chat INTEGER NOT NULL, seq INTEGER NOT NULL, mine INTEGER NOT NULL, text TEXT NOT NULL, PRIMARY KEY(chat, seq)) WITHOUT ROWID;";
const UPGRADE: [&str; 9] = [
    "ALTER TABLE messages ADD COLUMN id TEXT NOT NULL DEFAULT ''",
    "ALTER TABLE messages ADD COLUMN pin INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE messages ADD COLUMN ts INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE messages ADD COLUMN state INTEGER NOT NULL DEFAULT 0",
    "CREATE INDEX IF NOT EXISTS messages_by_id ON messages(chat, id)",
    "CREATE INDEX IF NOT EXISTS messages_by_time ON messages(chat, ts, seq)",
    "UPDATE chats SET name = '' WHERE name LIKE '%∙%'",
    "ALTER TABLE chats ADD COLUMN rank INTEGER NOT NULL DEFAULT 0",
    "UPDATE messages SET state = 2 WHERE mine = 1 AND state = 0",
];
const MERGE: &str = "BEGIN;
CREATE TEMP TABLE pairs AS SELECT l.id AS lid, p.id AS pn FROM chats l JOIN wa.lid_pn_mapping m ON l.jid = m.lid || '@lid' JOIN chats p ON p.jid = m.phone_number || '@s.whatsapp.net';
INSERT INTO messages(chat, seq, mine, text, id, pin, ts, state) SELECT pr.pn, (SELECT COALESCE(MAX(seq), 0) FROM messages WHERE chat = pr.pn) + ROW_NUMBER() OVER (PARTITION BY pr.pn ORDER BY m.ts, m.seq), m.mine, m.text, m.id, m.pin, m.ts, m.state FROM messages m JOIN pairs pr ON pr.lid = m.chat WHERE m.id = '' OR NOT EXISTS(SELECT 1 FROM messages x WHERE x.chat = pr.pn AND x.id = m.id);
UPDATE chats SET name = (SELECT l.name FROM chats l JOIN pairs pr ON pr.lid = l.id WHERE pr.pn = chats.id) WHERE name = '' AND id IN (SELECT pn FROM pairs);
DELETE FROM messages WHERE chat IN (SELECT lid FROM pairs);
DELETE FROM chats WHERE id IN (SELECT lid FROM pairs);
DROP TABLE pairs;
UPDATE chats SET jid = (SELECT m.phone_number || '@s.whatsapp.net' FROM wa.lid_pn_mapping m WHERE m.lid || '@lid' = chats.jid) WHERE jid LIKE '%@lid' AND EXISTS(SELECT 1 FROM wa.lid_pn_mapping m WHERE m.lid || '@lid' = chats.jid);
COMMIT;";

const CHAT: &str = "INSERT INTO chats(jid, name, rank) VALUES(?1, ?2, ?3)
    ON CONFLICT(jid) DO UPDATE SET name = CASE WHEN excluded.name <> '' AND excluded.rank >= rank THEN excluded.name ELSE name END, rank = CASE WHEN excluded.name <> '' AND excluded.rank >= rank THEN excluded.rank ELSE rank END RETURNING id";
const PUSH: u8 = 1;
const SAVED: u8 = 2;
const APPEND: &str = "INSERT INTO messages(chat, seq, mine, text, id, ts) SELECT ?1, COALESCE(MAX(seq), 0) + 1, ?2, ?3, ?4, ?5 FROM messages WHERE chat = ?1 HAVING ?4 = '' OR NOT EXISTS(SELECT 1 FROM messages WHERE chat = ?1 AND id = ?4)";
const PIN: &str = "UPDATE messages SET pin = ?3 WHERE id = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
const STATE: &str = "UPDATE messages SET state = MAX(state, ?3) WHERE id = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
const ROWS: &str = "SELECT mine, text, id, ts, pin, state FROM (SELECT seq, mine, text, id, ts, pin, state FROM messages WHERE chat = ?1 ORDER BY ts DESC, seq DESC LIMIT ?2 OFFSET ?3) ORDER BY ts, seq";
const OLDEST: &str = "SELECT id, mine, ts FROM messages WHERE chat = (SELECT id FROM chats WHERE jid = ?1) AND id <> '' AND ts > 0 ORDER BY ts, seq LIMIT 1";

pub async fn open() -> Result<SqliteStore, String> {
    SqliteStore::open(DB).await.map_err(|e| e.to_string())
}

pub fn contacts_due() -> bool {
    chats().and_then(|db| db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))).is_ok_and(|v| v == 0)
}

pub fn contacts_done() {
    let _ = chats().and_then(|db| db.execute_batch("PRAGMA user_version = 1"));
}

pub fn forget() {
    for file in [DB, CHATS] {
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{file}{suffix}"));
        }
    }
}

fn chats() -> rusqlite::Result<Connection> {
    let db = Connection::open(CHATS)?;
    db.execute_batch(SCHEMA)?;
    UPGRADE.iter().for_each(|alter| {
        let _ = db.execute(alter, []);
    });
    Ok(db)
}

fn write(events: &[Event]) -> rusqlite::Result<()> {
    let mut db = chats()?;
    let tx = db.transaction()?;
    for event in events {
        match event {
            Event::Message { chat, name, row } => {
                let name = if name.contains('∙') { "" } else { name.as_str() };
                let id: i64 = tx.query_row(CHAT, params![chat, name, PUSH], |r| r.get(0))?;
                tx.execute(APPEND, params![id, row.mine, row.text, row.id, row.ts as i64])?;
            }
            Event::Name { chat, name } => {
                tx.query_row(CHAT, params![chat, name, SAVED], |r| r.get::<_, i64>(0))?;
            }
            Event::Pin { chat, id, on } => {
                tx.execute(PIN, params![chat, id, on])?;
            }
            Event::Status { chat, id, state } => {
                tx.execute(STATE, params![chat, id, *state as u8])?;
            }
            _ => {}
        }
    }
    tx.commit()
}

pub fn save(events: &[Event]) {
    write(events).ok();
}

fn rows(db: &Connection, chat: i64, limit: u32, skip: usize) -> rusqlite::Result<Vec<Row>> {
    let mut page = db.prepare(ROWS)?;
    let rows = page.query_map(params![chat, limit, skip as i64], |r| {
        Ok(Row { mine: r.get(0)?, text: r.get(1)?, id: r.get(2)?, ts: r.get::<_, i64>(3)? as u64, pin: r.get(4)?, state: State::from_repr(r.get(5)?).unwrap_or_default() })
    })?;
    rows.collect()
}

fn merge(db: &Connection) {
    let attached = db.execute_batch(&format!("ATTACH DATABASE '{DB}' AS wa"));
    if attached.is_ok() && db.execute_batch(MERGE).is_err() {
        let _ = db.execute_batch("ROLLBACK");
    }
}

fn read() -> rusqlite::Result<Vec<Event>> {
    let db = chats()?;
    merge(&db);
    let all = db.prepare("SELECT id, jid, name FROM chats")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<Vec<(i64, String, String)>>>()?;
    let mut events = Vec::new();
    for (id, jid, name) in all {
        for row in rows(&db, id, RECENT, 0)? {
            events.push(Event::Message { chat: jid.clone(), name: name.clone(), row });
        }
    }
    Ok(events)
}

pub fn replay() -> impl Iterator<Item = Event> {
    read().unwrap_or_default().into_iter()
}

pub fn name(jid: &str) -> Option<String> {
    chats().ok()?.query_row("SELECT name FROM chats WHERE jid = ?1 AND name <> ''", [jid], |r| r.get(0)).ok()
}

pub fn before(jid: &str, loaded: usize) -> Vec<Row> {
    let older = |db: Connection| {
        let id = db.query_row("SELECT id FROM chats WHERE jid = ?1", [jid], |r| r.get(0))?;
        rows(&db, id, PAGE, loaded)
    };
    chats().and_then(older).unwrap_or_default()
}

pub fn oldest(jid: &str) -> Option<(String, bool, u64)> {
    let anchor = |r: &rusqlite::Row| Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? as u64));
    chats().ok()?.query_row(OLDEST, [jid], anchor).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(chat: &str, name: &str, text: String) -> Event {
        let row = Row { mine: false, id: text.clone(), text, ts: 0, pin: false, state: State::None };
        Event::Message { chat: chat.into(), name: name.into(), row }
    }

    #[test]
    fn replays_the_newest_per_chat_in_order_and_keeps_names() {
        let dir = std::env::temp_dir().join("wz_store_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::env::set_current_dir(&dir).unwrap();

        let mut events: Vec<Event> = (0..150).map(|i| message("a@s", "Alice", format!("m{i}"))).collect();
        events.extend((0..3).map(|i| message("b@s", "", format!("b{i}"))));
        events.push(message("a@s", "", "last".into()));
        save(&events);
        save(&[message("b@s", "Bob", "b3".into()), Event::Pin { chat: "b@s".into(), id: "b1".into(), on: true }]);

        let mut seen: Vec<(String, String, Row)> = replay()
            .filter_map(|e| match e {
                Event::Message { chat, name, row } => Some((chat, name, row)),
                _ => None,
            })
            .collect();
        let a: Vec<_> = seen.iter().filter(|m| m.0 == "a@s").collect();
        let b: Vec<_> = seen.iter().filter(|m| m.0 == "b@s").collect();
        assert_eq!(a.len(), 100);
        assert_eq!(a[0].2.text, "m51");
        assert_eq!(a[99].2.text, "last");
        assert!(a.iter().all(|m| m.1 == "Alice"));
        assert_eq!(b.iter().map(|m| m.2.text.as_str()).collect::<Vec<_>>(), ["b0", "b1", "b2", "b3"]);
        assert!(b.iter().all(|m| m.1 == "Bob"));
        assert!(b.iter().any(|m| m.2.text == "b1" && m.2.pin));
        seen.clear();

        let older = before("a@s", 100);
        assert_eq!(older.len(), PAGE as usize);
        assert_eq!(older[0].text, "m1");
        assert_eq!(older[49].text, "m50");
        assert!(before("a@s", 151).is_empty());

        forget();
        assert_eq!(replay().count(), 0);
    }
}
