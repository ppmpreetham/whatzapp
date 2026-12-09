use std::collections::HashMap;


use rusqlite::{params, Connection};

use crate::backend::event::Event;
use crate::backend::link::Link;
use crate::backend::kind::Kind;
use crate::backend::media::Media;
use crate::backend::poll::{unpack, Poll, SEP};
use crate::backend::quote::Quote;
use crate::backend::model::{Flags, Row, State};
use crate::storage::db::{chats, merge, Db};

pub const RECENT: u32 = 100;
pub const PAGE: u32 = 50;
const OPEN: usize = 30;
const ROWS: &str = "SELECT mine, text, id, ts, pin, state, kind, w, h, hash, cached, who, src, name, size, edited FROM (SELECT seq, mine, text, id, ts, pin, state, kind, w, h, hash, who, src, name, size, edited, EXISTS(SELECT 1 FROM thumbs WHERE thumbs.hash = messages.hash) AS cached FROM messages WHERE chat = ?1 ORDER BY ts DESC, seq DESC LIMIT ?2 OFFSET ?3) ORDER BY ts, seq";
const QUOTES: &str = "SELECT id, qid, qfrom, qkind, qtext, qhash, EXISTS(SELECT 1 FROM thumbs WHERE thumbs.hash = quotes.qhash) FROM quotes WHERE chat = ?1";
const POLLS: &str = "SELECT id, options, votes, most FROM polls WHERE chat = ?1";
const TALLY: &str = "SELECT emoji, COUNT(*) FROM reactions WHERE chat = (SELECT id FROM chats WHERE jid = ?1) AND id = ?2 GROUP BY emoji ORDER BY COUNT(*) DESC, emoji";
const TALLIES: &str = "SELECT id, emoji, COUNT(*) FROM reactions WHERE chat = ?1 GROUP BY id, emoji ORDER BY COUNT(*) DESC, emoji";
const LINKS: &str = "SELECT id, url, title, descr, hash FROM links WHERE chat = ?1";
const OLDEST: &str = "SELECT id, mine, ts FROM messages WHERE chat = (SELECT id FROM chats WHERE jid = ?1) AND id <> '' AND ts > 0 ORDER BY ts, seq LIMIT 1";

fn rows(db: &Connection, chat: i64, limit: u32, skip: usize) -> rusqlite::Result<Vec<Row>> {
    let mut page = db.prepare(ROWS)?;
    let mut rows = page
        .query_map(params![chat, limit, skip as i64], |r| {
            let kind = Kind::from_repr(r.get(6)?).unwrap_or_default();
            let media = Media { w: r.get(7)?, h: r.get(8)?, hash: r.get(9)?, cached: r.get(10)?, name: r.get(13)?, size: r.get::<_, i64>(14)? as u64, ..Media::default() };
            Ok(Row { mine: r.get(0)?, by: r.get(11)?, from: r.get(12)?, text: r.get(1)?, id: r.get(2)?, ts: r.get::<_, i64>(3)? as u64, pin: r.get(4)?, edited: r.get(15)?, kind, media: kind.attached().then_some(media), state: State::from_repr(r.get(5)?).unwrap_or_default(), ..Row::default() })
        })?
        .collect::<rusqlite::Result<Vec<Row>>>()?;
    let mut tallies: HashMap<String, Vec<(String, u32)>> = HashMap::new();
    for found in db.prepare(TALLIES)?.query_map([chat], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, u32>(2)?)))? {
        let (id, emoji, count) = found?;
        tallies.entry(id).or_default().push((emoji, count));
    }
    rows.iter_mut().for_each(|row| row.reactions = tallies.remove(&row.id).unwrap_or_default());
    let mut links: HashMap<String, Link> = HashMap::new();
    for found in db.prepare(LINKS)?.query_map([chat], |r| Ok((r.get::<_, String>(0)?, Link { url: r.get(1)?, title: r.get(2)?, desc: r.get(3)?, hash: r.get(4)?, thumb: Vec::new() })))? {
        let (id, link) = found?;
        links.insert(id, link);
    }
    rows.iter_mut().for_each(|row| row.link = links.remove(&row.id));
    let mut quotes: HashMap<String, Quote> = HashMap::new();
    for found in db.prepare(QUOTES)?.query_map([chat], |r| {
        let (hash, cached): (String, bool) = (r.get(5)?, r.get(6)?);
        let media = (!hash.is_empty()).then(|| Media { hash, cached, ..Media::default() });
        Ok((r.get::<_, String>(0)?, Quote { id: r.get(1)?, from: r.get(2)?, kind: Kind::from_repr(r.get(3)?).unwrap_or_default(), text: r.get(4)?, media }))
    })? {
        let (id, quote) = found?;
        quotes.insert(id, quote);
    }
    rows.iter_mut().for_each(|row| row.quote = quotes.remove(&row.id));
    let mut polls: HashMap<String, Poll> = HashMap::new();
    for found in db.prepare(POLLS)?.query_map([chat], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get(3)?)))? {
        let (id, options, votes, most) = found?;
        polls.insert(id, Poll { options: options.split(SEP).map(str::to_owned).collect(), votes: unpack(&votes), most, ..Poll::default() });
    }
    rows.iter_mut().for_each(|row| row.poll = polls.remove(&row.id));
    Ok(rows)
}

pub fn reacted(jid: &str, id: &str) -> Option<String> {
    let sql = "SELECT emoji FROM reactions WHERE chat = (SELECT id FROM chats WHERE jid = ?1) AND id = ?2 AND by = 'me'";
    chats().ok()?.query_row(sql, params![jid, id], |r| r.get(0)).ok()
}

pub fn poll(jid: &str, id: &str) -> Option<Poll> {
    let sql = "SELECT options, votes, secret, creator, most FROM polls WHERE id = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
    chats().ok()?.query_row(sql, params![jid, id], |r| Ok(Poll { options: r.get::<_, String>(0)?.split(SEP).map(str::to_owned).collect(), votes: unpack(&r.get::<_, String>(1)?), secret: r.get(2)?, creator: r.get(3)?, most: r.get(4)? })).ok()
}

pub fn ballots(jid: &str, id: &str) -> Vec<(String, Vec<u8>, Vec<u8>)> {
    let sql = "SELECT voter, payload, iv FROM votes WHERE poll = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1) ORDER BY ts, voter";
    let all = |db: Db| {
        let mut found = db.prepare(sql)?;
        found.query_map(params![jid, id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect()
    };
    chats().and_then(all).unwrap_or_default()
}

pub fn tally(jid: &str, id: &str) -> Vec<(String, u32)> {
    let count = |db: Db| {
        let mut found = db.prepare(TALLY)?;
        found.query_map(params![jid, id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect()
    };
    chats().and_then(count).unwrap_or_default()
}

fn read() -> rusqlite::Result<Vec<Event>> {
    let db = chats()?;
    merge(&db);
    let all = db.prepare("SELECT id, jid, name, unread, archived, pinned, muted FROM chats WHERE jid NOT LIKE '%@broadcast' AND jid NOT LIKE '%@newsletter' ORDER BY pinned DESC, (SELECT MAX(ts) FROM messages WHERE chat = chats.id) DESC")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)))?.collect::<rusqlite::Result<Vec<(i64, String, String, u32, bool, bool, bool)>>>()?;
    let mut events: Vec<Event> = db.prepare("SELECT id, name FROM labels ORDER BY rowid")?.query_map([], |r| Ok(Event::Label { id: r.get(0)?, name: r.get(1)?, deleted: false }))?.collect::<Result<_, _>>()?;
    for (rank, (id, jid, name, unread, archived, pinned, muted)) in all.into_iter().enumerate() {
        for row in rows(&db, id, if rank < OPEN { RECENT } else { 1 }, 0)? {
            events.push(Event::Message { chat: jid.clone(), name: name.clone(), row });
        }
        if unread > 0 || archived || pinned || muted {
            events.push(Event::Chat { chat: jid, unread: Some(unread), flags: Flags::ARCHIVED.when(archived) | Flags::PINNED.when(pinned) | Flags::MUTED.when(muted), mask: Flags::ARCHIVED | Flags::PINNED | Flags::MUTED });
        }
    }
    for tagged in db.prepare("SELECT label, jid FROM tagged")?.query_map([], |r| Ok(Event::Tagged { label: r.get(0)?, chat: r.get(1)?, on: true }))? {
        events.push(tagged?);
    }
    Ok(events)
}

pub fn replay() -> impl Iterator<Item = Event> {
    read().unwrap_or_default().into_iter()
}

pub fn before(jid: &str, loaded: usize, limit: usize) -> Vec<Row> {
    let older = |db: Db| {
        let id = db.query_row("SELECT id FROM chats WHERE jid = ?1", [jid], |r| r.get(0))?;
        rows(&db, id, limit as u32, loaded)
    };
    chats().and_then(older).unwrap_or_default()
}

const UNSENT: &str = "SELECT c.jid, m.id, m.text, q.qid, q.qfrom, q.qkind, q.qtext, n.mentions, n.key, m.kind, m.w, m.h, m.size, m.mime, m.hash, m.name, t.bytes FROM messages m JOIN chats c ON c.id = m.chat LEFT JOIN quotes q ON q.chat = m.chat AND q.id = m.id LEFT JOIN outbox n ON n.chat = m.chat AND n.id = m.id LEFT JOIN thumbs t ON t.hash = m.hash WHERE m.mine = 1 AND m.state = ?1 AND c.jid = ?2 AND m.id <> '' ORDER BY m.ts, m.id LIMIT 1";
const WAITING: &str = "SELECT DISTINCT c.jid FROM messages m JOIN chats c ON c.id = m.chat WHERE m.mine = 1 AND m.state = ?1 AND m.id <> ''";

const POSITION: &str = "SELECT (SELECT COUNT(*) FROM messages n WHERE n.chat = t.chat AND (n.ts, n.seq) > (t.ts, t.seq)) FROM messages t WHERE t.chat = (SELECT id FROM chats WHERE jid = ?1) AND t.id = ?2";

pub fn position(jid: &str, id: &str) -> Option<usize> {
    chats().ok()?.query_row(POSITION, params![jid, id], |r| r.get::<_, i64>(0)).ok().map(|n| n as usize)
}

pub fn times(jid: &str, id: &str) -> (u64, u64) {
    let sql = "SELECT delivered_at, read_at FROM messages WHERE id = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
    let found = chats().ok().and_then(|db| db.query_row(sql, params![jid, id], |r| Ok((r.get::<_, i64>(0)? as u64, r.get::<_, i64>(1)? as u64))).ok());
    found.unwrap_or_default()
}

pub fn waiting() -> Vec<String> {
    let all = |db: Db| {
        let mut found = db.prepare(WAITING)?;
        found.query_map([State::Sending as u8], |r| r.get(0))?.collect()
    };
    chats().and_then(all).unwrap_or_default()
}

pub fn unsent(chat: &str) -> Option<Row> {
    let found = |r: &rusqlite::Row| {
        let quote = r.get::<_, Option<String>>(3)?.map(|id| Ok::<_, rusqlite::Error>(Quote { id, from: r.get(4)?, kind: Kind::from_repr(r.get(5)?).unwrap_or_default(), text: r.get(6)?, media: None })).transpose()?;
        let mentions = r.get::<_, Option<String>>(7)?.map(|all| all.split(SEP).map(str::to_owned).collect()).unwrap_or_default();
        let kind = Kind::from_repr(r.get(9)?).unwrap_or_default();
        let media = Media { w: r.get(10)?, h: r.get(11)?, size: r.get::<_, i64>(12)? as u64, mime: r.get(13)?, hash: r.get(14)?, name: r.get(15)?, thumb: r.get::<_, Option<Vec<u8>>>(16)?.unwrap_or_default(), key: r.get::<_, Option<Vec<u8>>>(8)?.unwrap_or_default(), ..Media::default() };
        Ok(Row { mine: true, kind, id: r.get(1)?, text: r.get(2)?, quote, mentions, media: kind.attached().then_some(media), ..Row::default() })
    };
    chats().ok()?.query_row(UNSENT, params![State::Sending as u8, chat], found).ok()
}

pub struct Stored {
    pub hash: String,
    pub desc: Vec<u8>,
    pub kind: Kind,
    pub text: String,
    pub mine: bool,
    pub who: String,
}

pub fn stored(jid: &str, id: &str) -> Option<Stored> {
    let found = |r: &rusqlite::Row| Ok(Stored { hash: r.get(0)?, desc: r.get(1)?, kind: Kind::from_repr(r.get(2)?).unwrap_or_default(), text: r.get(3)?, mine: r.get(4)?, who: r.get(5)? });
    chats().ok()?.query_row("SELECT hash, desc, kind, text, mine, who FROM messages WHERE chat = (SELECT id FROM chats WHERE jid = ?1) AND id = ?2", params![jid, id], found).ok()
}

pub fn seen(jid: &str, id: &str) -> Vec<String> {
    let Ok(db) = chats() else { return Vec::new() };
    let Ok(mut query) = db.prepare("SELECT who FROM seen WHERE chat = (SELECT id FROM chats WHERE jid = ?1) AND id = ?2") else { return Vec::new() };
    query.query_map(params![jid, id], |r| r.get(0)).map(|rows| rows.flatten().collect()).unwrap_or_default()
}

pub fn oldest(jid: &str) -> Option<(String, bool, u64)> {
    let anchor = |r: &rusqlite::Row| Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? as u64));
    chats().ok()?.query_row(OLDEST, [jid], anchor).ok()
}
