use rusqlite::params;

use crate::backend::event::Event;
use crate::backend::model::{State, DELETED};
use crate::backend::poll::{pack, SEP};
use crate::storage::db::chats;

const CHAT: &str = "INSERT INTO chats(jid, name, rank) VALUES(?1, ?2, ?3)
    ON CONFLICT(jid) DO UPDATE SET name = CASE WHEN excluded.name <> '' AND excluded.rank >= rank THEN excluded.name ELSE name END, rank = CASE WHEN excluded.name <> '' AND excluded.rank >= rank THEN excluded.rank ELSE rank END RETURNING id, name";
const PUSH: u8 = 1;
const SAVED: u8 = 2;
const EDIT: &str = "UPDATE messages SET text = ?3, edited = 1 WHERE chat = (SELECT id FROM chats WHERE jid = ?1) AND id = ?2";
const REVOKE: &str = "UPDATE messages SET text = ?3, kind = 0, w = 0, h = 0, size = 0, mime = '', hash = '', desc = X'', name = '' WHERE chat = (SELECT id FROM chats WHERE jid = ?1) AND id = ?2";
const FORGET: &str = "DELETE FROM messages WHERE chat = (SELECT id FROM chats WHERE jid = ?1) AND id = ?2";
const OUTBOX: &str = "INSERT OR REPLACE INTO outbox(chat, id, mentions, key) VALUES(?1, ?2, ?3, ?4)";
const UNOUTBOX: &str = "DELETE FROM outbox WHERE id = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
const DELIVERED: &str = "UPDATE messages SET delivered_at = ?3 WHERE delivered_at = 0 AND id = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
const READ: &str = "UPDATE messages SET read_at = ?3 WHERE read_at = 0 AND id = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
const SEEN: &str = "INSERT OR IGNORE INTO seen(chat, id, who) SELECT id, ?2, ?3 FROM chats WHERE jid = ?1";
const THUMB: &str = "INSERT OR IGNORE INTO thumbs(hash, bytes) VALUES(?1, ?2)";
const APPEND: &str = "INSERT INTO messages(chat, seq, mine, text, id, ts, kind, w, h, size, mime, hash, desc, who, src, name, state) SELECT ?1, COALESCE(MAX(seq), 0) + 1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16 FROM messages WHERE chat = ?1 HAVING ?4 = '' OR NOT EXISTS(SELECT 1 FROM messages WHERE chat = ?1 AND id = ?4)";
const LINK: &str = "INSERT OR REPLACE INTO links(chat, id, url, title, descr, hash) VALUES(?1, ?2, ?3, ?4, ?5, ?6)";
const POLL: &str = "INSERT OR IGNORE INTO polls(chat, id, options, secret, creator, most) VALUES(?1, ?2, ?3, ?4, ?5, ?6)";
const VOTE: &str = "INSERT INTO votes(chat, poll, voter, ts, payload, iv) SELECT id, ?2, ?3, ?4, ?5, ?6 FROM chats WHERE jid = ?1 ON CONFLICT(chat, poll, voter) DO UPDATE SET ts = excluded.ts, payload = excluded.payload, iv = excluded.iv WHERE excluded.ts >= votes.ts";
const TALLIED: &str = "UPDATE polls SET votes = ?3 WHERE id = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
const QUOTE: &str = "INSERT OR REPLACE INTO quotes(chat, id, qid, qfrom, qkind, qtext, qhash) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7)";
const PIN: &str = "UPDATE messages SET pin = ?3 WHERE id = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
const STATE: &str = "UPDATE messages SET state = ?3 WHERE id = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
const STATE_OF: &str = "SELECT state FROM messages WHERE id = ?2 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
const REACT: &str = "INSERT OR REPLACE INTO reactions(chat, id, by, emoji) SELECT id, ?2, ?3, ?4 FROM chats WHERE jid = ?1";
const UNREACT: &str = "DELETE FROM reactions WHERE id = ?2 AND by = ?3 AND chat = (SELECT id FROM chats WHERE jid = ?1)";
const CHAT_FLAGS: &str = "UPDATE chats SET unread = COALESCE(?2, unread), archived = COALESCE(?3, archived), pinned = COALESCE(?4, pinned), muted = COALESCE(?5, muted) WHERE jid = ?1";

fn write(events: &mut [Event]) -> rusqlite::Result<()> {
    let db = chats()?;
    let tx = db.unchecked_transaction()?;
    for event in events.iter_mut() {
        match event {
            Event::Message { chat, name, row } => {
                let given = if name.contains('∙') { "" } else { name.as_str() };
                let (id, stored): (i64, String) = tx.query_row(CHAT, params![&*chat, given, PUSH], |r| Ok((r.get(0)?, r.get(1)?)))?;
                *name = stored;
                let m = row.media.as_ref();
                let at = params![id, row.mine, row.text, row.id, row.ts as i64, row.kind as u8, m.map_or(0, |m| m.w), m.map_or(0, |m| m.h), m.map_or(0, |m| m.size as i64), m.map_or("", |m| m.mime.as_str()), m.map_or("", |m| m.hash.as_str()), m.map_or(&[][..], |m| m.desc.as_slice()), row.by, row.from, m.map_or("", |m| m.name.as_str()), row.state as u8];
                tx.execute(APPEND, at)?;
                let key = m.map_or(&[][..], |m| m.key.as_slice());
                if !row.mentions.is_empty() || !key.is_empty() {
                    tx.execute(OUTBOX, params![id, row.id, row.mentions.join(SEP), key])?;
                }
                if let Some(m) = m.filter(|m| !m.hash.is_empty() && !m.thumb.is_empty()) {
                    tx.execute(THUMB, params![m.hash, m.thumb])?;
                }
                if let Some(p) = &row.poll {
                    tx.execute(POLL, params![id, row.id, p.options.join(SEP), p.secret, p.creator, p.most])?;
                }
                if let Some(q) = &row.quote {
                    let media = q.media.as_ref();
                    tx.execute(QUOTE, params![id, row.id, q.id, q.from, q.kind as u8, q.text, media.map_or("", |m| m.hash.as_str())])?;
                    if let Some(m) = media.filter(|m| !m.hash.is_empty() && !m.thumb.is_empty()) {
                        tx.execute(THUMB, params![m.hash, m.thumb])?;
                    }
                }
                if let Some(l) = &row.link {
                    tx.execute(LINK, params![id, row.id, l.url, l.title, l.desc, l.hash])?;
                    if !l.thumb.is_empty() {
                        tx.execute(THUMB, params![l.hash, l.thumb])?;
                    }
                }
            }
            Event::Name { chat, name, saved } => {
                let rank = if *saved { SAVED } else { PUSH };
                *name = tx.query_row(CHAT, params![&*chat, &*name, rank], |r| r.get(1))?;
            }
            Event::Chat { chat, unread, archived, pinned, muted } => {
                tx.execute(CHAT_FLAGS, params![&*chat, *unread, *archived, *pinned, *muted])?;
            }
            Event::Unread(chat) => {
                tx.execute("UPDATE chats SET unread = unread + 1 WHERE jid = ?1", [&*chat])?;
            }
            Event::Reaction { chat, id, by, emoji } => {
                if emoji.is_empty() {
                    tx.execute(UNREACT, params![&*chat, &*id, &*by])?;
                } else {
                    tx.execute(REACT, params![&*chat, &*id, &*by, &*emoji])?;
                }
            }
            Event::Vote { chat, poll, voter, ts, payload, iv } => {
                tx.execute(VOTE, params![&*chat, &*poll, &*voter, *ts as i64, &*payload, &*iv])?;
            }
            Event::Votes { chat, id, votes } => {
                tx.execute(TALLIED, params![&*chat, &*id, pack(votes)])?;
            }
            Event::Pin { chat, id, on } => {
                tx.execute(PIN, params![&*chat, &*id, *on])?;
            }
            Event::Edited { chat, id, text } => {
                tx.execute(EDIT, params![&*chat, &*id, &*text])?;
            }
            Event::Deleted { chat, id, everyone } => {
                if *everyone {
                    tx.execute(REVOKE, params![&*chat, &*id, DELETED])?;
                } else {
                    tx.execute(FORGET, params![&*chat, &*id])?;
                    tx.execute(UNOUTBOX, params![&*chat, &*id])?;
                }
            }
            Event::Seen { chat, id, who } => {
                tx.execute(SEEN, params![&*chat, &*id, &*who])?;
            }
            Event::Status { chat, id, state, at } => {
                let now = tx.query_row(STATE_OF, params![&*chat, &*id], |r| r.get(0)).ok().and_then(State::from_repr).unwrap_or_default();
                tx.execute(STATE, params![&*chat, &*id, now.advance(*state) as u8])?;
                if matches!(state, State::Delivered | State::Read) {
                    tx.execute(DELIVERED, params![&*chat, &*id, *at as i64])?;
                }
                if *state == State::Read {
                    tx.execute(READ, params![&*chat, &*id, *at as i64])?;
                }
                if state.sent() {
                    tx.execute(UNOUTBOX, params![&*chat, &*id])?;
                }
            }
            _ => {}
        }
    }
    tx.commit()
}

pub fn save(events: &mut [Event]) {
    write(events).ok();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::model::Row;
    use crate::storage::messages::times;

    fn status(id: &str, state: State, at: u64) -> Event {
        Event::Status { chat: "7@s.whatsapp.net".into(), id: id.into(), state, at }
    }

    #[test]
    fn keeps_the_first_delivered_and_read_times() {
        let _alone = crate::storage::SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let chat = "7@s.whatsapp.net";
        let message = |id: &str| Event::Message { chat: chat.into(), name: String::new(), row: Row::sending(id.into(), "hi".into()) };
        save(&mut [message("a"), message("b"), message("c")]);
        save(&mut [status("a", State::Sent, 50), status("a", State::Delivered, 100), status("a", State::Read, 200), status("a", State::Delivered, 300), status("a", State::Read, 400)]);
        assert_eq!(times(chat, "a"), (100, 200), "later receipts never move the times");
        save(&mut [status("b", State::Read, 500)]);
        assert_eq!(times(chat, "b"), (500, 500), "a read receipt alone also says when it was delivered");
        save(&mut [status("c", State::Sent, 60)]);
        assert_eq!(times(chat, "c"), (0, 0), "being sent is not a receipt");
        assert_eq!(times(chat, "missing"), (0, 0));
    }
}
