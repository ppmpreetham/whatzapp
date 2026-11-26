use rusqlite::{params, Connection};
use whatsapp_rust::prelude::*;

use super::event::Event;

const DB: &str = "whatsapp.db";
const CHATS: &str = "whatsapp.chats.db";
const RECENT: u32 = 100;

const SCHEMA: &str = "
PRAGMA journal_mode=WAL;
PRAGMA synchronous=NORMAL;
CREATE TABLE IF NOT EXISTS chats(id INTEGER PRIMARY KEY, jid TEXT UNIQUE NOT NULL, name TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS messages(chat INTEGER NOT NULL, seq INTEGER NOT NULL, mine INTEGER NOT NULL, text TEXT NOT NULL, PRIMARY KEY(chat, seq)) WITHOUT ROWID;";

const CHAT: &str = "INSERT INTO chats(jid, name) VALUES(?1, ?2)
    ON CONFLICT(jid) DO UPDATE SET name = CASE WHEN excluded.name <> '' THEN excluded.name ELSE name END RETURNING id";
const APPEND: &str = "INSERT INTO messages SELECT ?1, COALESCE(MAX(seq), 0) + 1, ?2, ?3 FROM messages WHERE chat = ?1";
const NEWEST: &str = "SELECT mine, text FROM (SELECT seq, mine, text FROM messages WHERE chat = ?1 ORDER BY seq DESC LIMIT ?2) ORDER BY seq";

pub async fn open() -> Result<SqliteStore, String> {
    SqliteStore::open(DB).await.map_err(|e| e.to_string())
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
    Ok(db)
}

fn write(events: &[Event]) -> rusqlite::Result<()> {
    let mut db = chats()?;
    let tx = db.transaction()?;
    for event in events {
        if let Event::Message { chat, name, mine, text } = event {
            let id: i64 = tx.query_row(CHAT, params![chat, name], |row| row.get(0))?;
            tx.execute(APPEND, params![id, mine, text])?;
        }
    }
    tx.commit()
}

pub fn save(events: &[Event]) {
    write(events).ok();
}

fn read() -> rusqlite::Result<Vec<Event>> {
    let db = chats()?;
    let mut all = db.prepare("SELECT id, jid, name FROM chats")?;
    let mut newest = db.prepare(NEWEST)?;
    let mut events = Vec::new();
    for chat in all.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?)))? {
        let (id, jid, name) = chat?;
        for message in newest.query_map(params![id, RECENT], |row| Ok((row.get::<_, bool>(0)?, row.get::<_, String>(1)?)))? {
            let (mine, text) = message?;
            events.push(Event::Message { chat: jid.clone(), name: name.clone(), mine, text });
        }
    }
    Ok(events)
}

pub fn replay() -> impl Iterator<Item = Event> {
    read().unwrap_or_default().into_iter()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(chat: &str, name: &str, text: String) -> Event {
        Event::Message { chat: chat.into(), name: name.into(), mine: false, text }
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
        save(&[message("b@s", "Bob", "b3".into())]);

        let mut seen: Vec<(String, String, String)> = replay()
            .filter_map(|e| match e {
                Event::Message { chat, name, text, .. } => Some((chat, name, text)),
                _ => None,
            })
            .collect();
        let a: Vec<_> = seen.iter().filter(|m| m.0 == "a@s").collect();
        let b: Vec<_> = seen.iter().filter(|m| m.0 == "b@s").collect();
        assert_eq!(a.len(), 100);
        assert_eq!(a[0].2, "m51");
        assert_eq!(a[99].2, "last");
        assert!(a.iter().all(|m| m.1 == "Alice"));
        assert_eq!(b.iter().map(|m| m.2.as_str()).collect::<Vec<_>>(), ["b0", "b1", "b2", "b3"]);
        assert!(b.iter().all(|m| m.1 == "Bob"));
        seen.clear();

        forget();
        assert_eq!(replay().count(), 0);
    }
}
