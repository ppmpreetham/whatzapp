use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

use rusqlite::Connection;
use whatsapp_rust::prelude::*;

use super::{dir, root};

const SESSION: &str = "whatsapp.db";
const CHATS: &str = "chats.db";
const FILES: [(&str, &str); 2] = [("whatsapp.db", SESSION), ("whatsapp.chats.db", CHATS)];
const SUFFIXES: [&str; 3] = ["", "-wal", "-shm"];

const SCHEMA: &str = "
PRAGMA journal_mode=WAL;
PRAGMA synchronous=NORMAL;
CREATE TABLE IF NOT EXISTS chats(id INTEGER PRIMARY KEY, jid TEXT UNIQUE NOT NULL, name TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS messages(chat INTEGER NOT NULL, seq INTEGER NOT NULL, mine INTEGER NOT NULL, text TEXT NOT NULL, PRIMARY KEY(chat, seq)) WITHOUT ROWID;";
const UPGRADE: [&str; 41] = [
    "ALTER TABLE messages ADD COLUMN id TEXT NOT NULL DEFAULT ''",
    "ALTER TABLE messages ADD COLUMN pin INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE messages ADD COLUMN ts INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE messages ADD COLUMN state INTEGER NOT NULL DEFAULT 0",
    "CREATE INDEX IF NOT EXISTS messages_by_id ON messages(chat, id)",
    "CREATE INDEX IF NOT EXISTS messages_by_time ON messages(chat, ts, seq)",
    "UPDATE chats SET name = '' WHERE name LIKE '%∙%'",
    "ALTER TABLE chats ADD COLUMN rank INTEGER NOT NULL DEFAULT 0",
    "UPDATE messages SET state = 2 WHERE mine = 1 AND state = 0",
    "ALTER TABLE messages ADD COLUMN kind INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE messages ADD COLUMN w INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE messages ADD COLUMN h INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE messages ADD COLUMN size INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE messages ADD COLUMN mime TEXT NOT NULL DEFAULT ''",
    "ALTER TABLE messages ADD COLUMN hash TEXT NOT NULL DEFAULT ''",
    "ALTER TABLE messages ADD COLUMN desc BLOB NOT NULL DEFAULT X''",
    "CREATE TABLE IF NOT EXISTS reactions(chat INTEGER NOT NULL, id TEXT NOT NULL, by TEXT NOT NULL, emoji TEXT NOT NULL, PRIMARY KEY(chat, id, by)) WITHOUT ROWID",
    "CREATE TABLE IF NOT EXISTS thumbs(hash TEXT PRIMARY KEY, bytes BLOB NOT NULL) WITHOUT ROWID",
    "ALTER TABLE chats ADD COLUMN unread INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE chats ADD COLUMN archived INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE chats ADD COLUMN pinned INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE chats ADD COLUMN muted INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE messages ADD COLUMN name TEXT NOT NULL DEFAULT ''",
    "ALTER TABLE messages ADD COLUMN who TEXT NOT NULL DEFAULT ''",
    "ALTER TABLE messages ADD COLUMN src TEXT NOT NULL DEFAULT ''",
    "CREATE TABLE IF NOT EXISTS votes(chat INTEGER NOT NULL, poll TEXT NOT NULL, voter TEXT NOT NULL, ts INTEGER NOT NULL, payload BLOB NOT NULL, iv BLOB NOT NULL, PRIMARY KEY(chat, poll, voter)) WITHOUT ROWID",
    "CREATE TABLE IF NOT EXISTS polls(chat INTEGER NOT NULL, id TEXT NOT NULL, options TEXT NOT NULL, PRIMARY KEY(chat, id)) WITHOUT ROWID",
    "ALTER TABLE polls ADD COLUMN secret BLOB NOT NULL DEFAULT X''",
    "ALTER TABLE polls ADD COLUMN creator TEXT NOT NULL DEFAULT ''",
    "ALTER TABLE polls ADD COLUMN votes TEXT NOT NULL DEFAULT ''",
    "ALTER TABLE polls ADD COLUMN most INTEGER NOT NULL DEFAULT 1",
    "CREATE TABLE IF NOT EXISTS links(chat INTEGER NOT NULL, id TEXT NOT NULL, url TEXT NOT NULL, title TEXT NOT NULL, descr TEXT NOT NULL, hash TEXT NOT NULL, PRIMARY KEY(chat, id)) WITHOUT ROWID",
    "CREATE TABLE IF NOT EXISTS quotes(chat INTEGER NOT NULL, id TEXT NOT NULL, qid TEXT NOT NULL, qfrom TEXT NOT NULL, qkind INTEGER NOT NULL, qtext TEXT NOT NULL, qhash TEXT NOT NULL, PRIMARY KEY(chat, id)) WITHOUT ROWID",
    "ALTER TABLE messages ADD COLUMN edited INTEGER NOT NULL DEFAULT 0",
    "CREATE TABLE IF NOT EXISTS seen(chat INTEGER NOT NULL, id TEXT NOT NULL, who TEXT NOT NULL, PRIMARY KEY(chat, id, who)) WITHOUT ROWID",
    "CREATE TABLE IF NOT EXISTS pending_sync(chat TEXT NOT NULL, sender TEXT NOT NULL, id TEXT NOT NULL, notification BLOB NOT NULL, PRIMARY KEY(chat, sender, id)) WITHOUT ROWID",
    "CREATE TABLE IF NOT EXISTS outbox(chat INTEGER NOT NULL, id TEXT NOT NULL, mentions TEXT NOT NULL, PRIMARY KEY(chat, id)) WITHOUT ROWID",
    "ALTER TABLE outbox ADD COLUMN key BLOB NOT NULL DEFAULT X''",
    "CREATE INDEX IF NOT EXISTS messages_by_state ON messages(state, mine)",
    "DROP INDEX IF EXISTS messages_by_id",
    "CREATE UNIQUE INDEX IF NOT EXISTS messages_unique ON messages(chat, id) WHERE id <> ''",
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

pub async fn open() -> Result<SqliteStore, String> {
    SqliteStore::open(&root().join(SESSION).to_string_lossy()).await.map_err(|e| e.to_string())
}

pub fn migrate() {
    for (old, new) in FILES {
        for suffix in SUFFIXES {
            let to = root().join(format!("{new}{suffix}"));
            if !to.exists() {
                let _ = std::fs::rename(format!("{old}{suffix}"), to);
            }
        }
    }
}

fn wipe(db: &Connection) {
    let tables: Vec<String> = db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'").and_then(|mut all| all.query_map([], |r| r.get(0))?.collect()).unwrap_or_default();
    for table in tables {
        let _ = db.execute(&format!("DROP TABLE IF EXISTS \"{table}\""), []);
    }
    let _ = db.execute_batch("PRAGMA user_version = 0");
}

pub fn forget() {
    if let Ok(db) = chats() {
        wipe(&db);
    }
    if let Ok(mut ready) = READY.lock() {
        *ready = false;
    }
    EPOCH.fetch_add(1, Ordering::SeqCst);
    for suffix in SUFFIXES {
        let _ = std::fs::remove_file(root().join(format!("{SESSION}{suffix}")));
    }
    for folder in ["avatars", "media"] {
        let _ = std::fs::remove_dir_all(dir(folder));
    }
}

pub fn contacts_due() -> bool {
    chats().and_then(|db| db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))).is_ok_and(|v| v < 2)
}

pub fn contacts_done() {
    let _ = chats().and_then(|db| db.execute_batch("PRAGMA user_version = 2"));
}

const FTS: &str = "BEGIN;
CREATE VIRTUAL TABLE fts USING fts5(text, content='', tokenize='unicode61 remove_diacritics 2');
CREATE TRIGGER messages_fts AFTER INSERT ON messages BEGIN INSERT INTO fts(rowid, text) VALUES (new.chat * 4294967296 + new.seq, new.text); END;
INSERT INTO fts(rowid, text) SELECT chat * 4294967296 + seq, text FROM messages;
COMMIT;";

thread_local! {
    static LOCAL: RefCell<Option<(u32, Rc<Connection>)>> = const { RefCell::new(None) };
}

static EPOCH: AtomicU32 = AtomicU32::new(0);
static READY: Mutex<bool> = Mutex::new(false);

pub fn index() {
    std::thread::spawn(build);
}

pub fn build() {
    let _ = chats().map(|db| {
        let missing = db.query_row("SELECT count(*) FROM sqlite_master WHERE name = 'fts'", [], |r| r.get::<_, i64>(0)).is_ok_and(|n| n == 0);
        if missing && db.execute_batch(FTS).is_err() {
            let _ = db.execute_batch("ROLLBACK");
        }
    });
}

pub fn chats() -> rusqlite::Result<Rc<Connection>> {
    let epoch = EPOCH.load(Ordering::SeqCst);
    if let Some(db) = LOCAL.with_borrow(|slot| slot.as_ref().filter(|(at, _)| *at == epoch).map(|(_, db)| Rc::clone(db))) {
        return Ok(db);
    }
    let db = Connection::open(root().join(CHATS))?;
    db.execute_batch("PRAGMA synchronous=NORMAL")?;
    if let Ok(mut ready) = READY.lock() {
        if !*ready {
            db.execute_batch(SCHEMA)?;
            UPGRADE.iter().for_each(|alter| {
                let _ = db.execute(alter, []);
            });
            *ready = true;
        }
    }
    let db = Rc::new(db);
    LOCAL.set(Some((epoch, Rc::clone(&db))));
    Ok(db)
}

pub fn merge(db: &Connection) {
    let session = root().join(SESSION).to_string_lossy().into_owned();
    if db.execute("ATTACH DATABASE ?1 AS wa", [session]).is_ok() && db.execute_batch(MERGE).is_err() {
        let _ = db.execute_batch("ROLLBACK");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;
    use std::time::Instant;

    fn count(db: &Connection) -> i64 {
        db.query_row("SELECT count(*) FROM chats", [], |r| r.get(0)).unwrap()
    }

    #[test]
    fn one_connection_per_thread_and_forget_wipes_every_thread() {
        let first = chats().unwrap();
        assert!(Rc::ptr_eq(&first, &chats().unwrap()), "a thread reuses its connection");
        first.execute("INSERT INTO chats(jid, name) VALUES('x@s.whatsapp.net', 'x')", []).unwrap();

        let start = Instant::now();
        (0..1000).for_each(|_| assert_eq!(count(&chats().unwrap()), 1));
        assert!(start.elapsed().as_millis() < 500, "1000 calls took {:?}", start.elapsed());

        let (ready, hold) = channel();
        let (go, wait) = channel::<()>();
        let other = std::thread::spawn(move || {
            assert_eq!(count(&chats().unwrap()), 1, "another thread sees committed rows");
            ready.send(()).unwrap();
            wait.recv().unwrap();
            let db = chats().unwrap();
            (count(&db), db.query_row("SELECT count(*) FROM messages", [], |r| r.get::<_, i64>(0)).unwrap())
        });
        hold.recv().unwrap();
        forget();
        go.send(()).unwrap();
        assert_eq!(other.join().unwrap(), (0, 0), "a thread that held a connection reopens onto the fresh schema");
        assert!(!Rc::ptr_eq(&first, &chats().unwrap()));
        assert_eq!(count(&chats().unwrap()), 0);
    }
}
