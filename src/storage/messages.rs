use std::collections::HashSet;

use rusqlite::{params, Connection};

use super::db::{chats, merge};
use crate::backend::event::{Event, Row, State};

const RECENT: u32 = 100;
pub const PAGE: u32 = 50;
const OPEN: usize = 30;

const CHAT: &str = "INSERT INTO chats(jid, name, rank) VALUES(?1, ?2, ?3)
    ON CONFLICT(jid) DO UPDATE SET name = CASE WHEN excluded.name <> '' AND excluded.rank >= rank THEN excluded.name ELSE name END, rank = CASE WHEN excluded.name <> '' AND excluded.rank >= rank THEN excluded.rank ELSE rank END RETURNING id, name";
const PUSH: u8 = 1;
const SAVED: u8 = 2;
const THUMB: &str = "INSERT OR IGNORE INTO thumbs(hash, bytes) VALUES(?1, ?2)";
const APPEND: &str = "INSERT INTO messages(chat, seq, mine, text, id, ts, kind, w, h, size, mime, hash, desc) SELECT ?1, COALESCE(MAX(seq), 0) + 1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12 FROM messages WHERE chat = ?1 HAVING ?4 = '' OR NOT EXISTS(SELECT 1 FROM messages WHERE chat = ?1 AND id = ?4)";
const PIN: &str = "UPDATE messages SET pin = ?3 WHERE id = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
const STATE: &str = "UPDATE messages SET state = MAX(state, ?3) WHERE id = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
const ROWS: &str = "SELECT mine, text, id, ts, pin, state FROM (SELECT seq, mine, text, id, ts, pin, state FROM messages WHERE chat = ?1 ORDER BY ts DESC, seq DESC LIMIT ?2 OFFSET ?3) ORDER BY ts, seq";
const CHAT_FLAGS: &str = "UPDATE chats SET unread = COALESCE(?2, unread), archived = COALESCE(?3, archived), pinned = COALESCE(?4, pinned) WHERE jid = ?1";
const OLDEST: &str = "SELECT id, mine, ts FROM messages WHERE chat = (SELECT id FROM chats WHERE jid = ?1) AND id <> '' AND ts > 0 ORDER BY ts, seq LIMIT 1";

fn write(events: &mut [Event]) -> rusqlite::Result<()> {
    let mut db = chats()?;
    let tx = db.transaction()?;
    for event in events.iter_mut() {
        match event {
            Event::Message { chat, name, row } => {
                let given = if name.contains('∙') { "" } else { name.as_str() };
                let (id, stored): (i64, String) = tx.query_row(CHAT, params![&*chat, given, PUSH], |r| Ok((r.get(0)?, r.get(1)?)))?;
                *name = stored;
                let m = row.media.as_ref();
                let at = params![id, row.mine, row.text, row.id, row.ts as i64, m.map_or(0, |m| m.kind), m.map_or(0, |m| m.w), m.map_or(0, |m| m.h), m.map_or(0, |m| m.size as i64), m.map_or("", |m| m.mime.as_str()), m.map_or("", |m| m.hash.as_str()), m.map_or(&[][..], |m| m.desc.as_slice())];
                tx.execute(APPEND, at)?;
                if let Some(m) = m.filter(|m| !m.hash.is_empty() && !m.thumb.is_empty()) {
                    tx.execute(THUMB, params![m.hash, m.thumb])?;
                }
            }
            Event::Name { chat, name, saved } => {
                let rank = if *saved { SAVED } else { PUSH };
                *name = tx.query_row(CHAT, params![&*chat, &*name, rank], |r| r.get(1))?;
            }
            Event::Chat { chat, unread, archived, pinned } => {
                tx.execute(CHAT_FLAGS, params![&*chat, *unread, *archived, *pinned])?;
            }
            Event::Unread(chat) => {
                tx.execute("UPDATE chats SET unread = unread + 1 WHERE jid = ?1", [&*chat])?;
            }
            Event::Pin { chat, id, on } => {
                tx.execute(PIN, params![&*chat, &*id, *on])?;
            }
            Event::Status { chat, id, state } => {
                tx.execute(STATE, params![&*chat, &*id, *state as u8])?;
            }
            _ => {}
        }
    }
    tx.commit()
}

pub fn save(events: &mut [Event]) {
    write(events).ok();
}

fn rows(db: &Connection, chat: i64, limit: u32, skip: usize) -> rusqlite::Result<Vec<Row>> {
    let mut page = db.prepare(ROWS)?;
    let rows = page.query_map(params![chat, limit, skip as i64], |r| {
        Ok(Row { mine: r.get(0)?, text: r.get(1)?, id: r.get(2)?, ts: r.get::<_, i64>(3)? as u64, pin: r.get(4)?, media: None, state: State::from_repr(r.get(5)?).unwrap_or_default() })
    })?;
    rows.collect()
}

fn read() -> rusqlite::Result<Vec<Event>> {
    let db = chats()?;
    merge(&db);
    let all = db.prepare("SELECT id, jid, name, unread, archived, pinned FROM chats WHERE jid NOT LIKE '%@broadcast' AND jid NOT LIKE '%@newsletter' ORDER BY pinned DESC, (SELECT MAX(ts) FROM messages WHERE chat = chats.id) DESC")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?.collect::<rusqlite::Result<Vec<(i64, String, String, u32, bool, bool)>>>()?;
    let mut events = Vec::new();
    for (rank, (id, jid, name, unread, archived, pinned)) in all.into_iter().enumerate() {
        for row in rows(&db, id, if rank < OPEN { RECENT } else { 1 }, 0)? {
            events.push(Event::Message { chat: jid.clone(), name: name.clone(), row });
        }
        if unread > 0 || archived || pinned {
            events.push(Event::Chat { chat: jid, unread: Some(unread), archived: Some(archived), pinned: Some(pinned) });
        }
    }
    Ok(events)
}

pub fn replay() -> impl Iterator<Item = Event> {
    read().unwrap_or_default().into_iter()
}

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

pub fn before(jid: &str, loaded: usize, limit: usize) -> Vec<Row> {
    let older = |db: Connection| {
        let id = db.query_row("SELECT id FROM chats WHERE jid = ?1", [jid], |r| r.get(0))?;
        rows(&db, id, limit as u32, loaded)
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
    use crate::backend::media::{Media, IMAGE};

    fn message(chat: &str, name: &str, text: String) -> Event {
        let row = Row { mine: false, id: text.clone(), text, ts: 0, pin: false, media: None, state: State::None };
        Event::Message { chat: chat.into(), name: name.into(), row }
    }

    #[test]
    fn replays_the_newest_per_chat_in_order_and_keeps_names() {
        let dir = std::env::temp_dir().join("wz_store_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        unsafe { std::env::set_var("WHATZAPP_HOME", &dir) };

        let mut events: Vec<Event> = (0..150).map(|i| message("a@s", "Alice", format!("m{i}"))).collect();
        events.extend((0..3).map(|i| message("b@s", "", format!("b{i}"))));
        events.push(message("a@s", "", "last".into()));
        save(&mut events);
        save(&mut [message("b@s", "Bob", "b3".into()), Event::Pin { chat: "b@s".into(), id: "b1".into(), on: true }]);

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

        let older = before("a@s", 100, PAGE as usize);
        assert_eq!(older.len(), PAGE as usize);
        assert_eq!(older[0].text, "m1");
        assert_eq!(older[49].text, "m50");
        assert!(before("a@s", 151, 50).is_empty());
        crate::storage::db::build();
        let found = hits("a@s", "m10");
        assert_eq!((found.len(), found.first().copied(), found.last().copied()), (11, Some(41), Some(140)));
        assert!(hits("a@s", "zzz").is_empty());

        let mut ranked = [Event::Name { chat: "a@s".into(), name: "Ally".into(), saved: true }, message("a@s", "Alice", "again".into())];
        save(&mut ranked);
        assert!(matches!(&ranked[1], Event::Message { name, .. } if name == "Ally"));

        save(&mut [Event::Unread("b@s".into()), Event::Unread("b@s".into()), Event::Chat { chat: "a@s".into(), unread: None, archived: Some(true), pinned: Some(true) }]);
        let flags: Vec<_> = replay().filter_map(|e| if let Event::Chat { chat, unread, archived, .. } = e { Some((chat, unread, archived)) } else { None }).collect();
        assert!(flags.contains(&("b@s".into(), Some(2), Some(false))));
        assert!(flags.contains(&("a@s".into(), Some(0), Some(true))));

        let media = Media { kind: IMAGE, w: 640, h: 480, size: 9, mime: "image/jpeg".into(), hash: "ab12".into(), desc: vec![1, 2], thumb: vec![7, 7] };
        let row = Row { mine: false, id: "img".into(), text: "Photo".into(), ts: 5, pin: false, media: Some(media), state: State::None };
        save(&mut [Event::Message { chat: "c@s".into(), name: String::new(), row }]);
        let db = chats().unwrap();
        let stored: (u8, u32, u32, i64, String, String, Vec<u8>) = db.query_row("SELECT kind, w, h, size, mime, hash, desc FROM messages WHERE id = 'img'", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?))).unwrap();
        assert_eq!(stored, (IMAGE, 640, 480, 9, "image/jpeg".into(), "ab12".into(), vec![1, 2]));
        assert_eq!(db.query_row("SELECT bytes FROM thumbs WHERE hash = 'ab12'", [], |r| r.get::<_, Vec<u8>>(0)).unwrap(), vec![7, 7]);
        drop(db);

        crate::storage::db::forget();
        assert_eq!(replay().count(), 0);
    }
}
