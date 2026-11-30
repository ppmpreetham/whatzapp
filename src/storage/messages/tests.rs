use super::*;
use crate::backend::event::Event;
use crate::backend::link::Link;
use crate::backend::kind::Kind;
use crate::backend::poll::Poll;
use crate::backend::media::Media;
use crate::backend::model::{Row, State};
use crate::storage::db::chats;

fn message(chat: &str, name: &str, text: String) -> Event {
    let row = Row { mine: false, id: text.clone(), text, ts: 0, pin: false, media: None, state: State::None, ..Row::default() };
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

    save(&mut [Event::Unread("b@s".into()), Event::Unread("b@s".into()), Event::Chat { chat: "a@s".into(), unread: None, archived: Some(true), pinned: Some(true), muted: None }]);
    let flags: Vec<_> = replay().filter_map(|e| if let Event::Chat { chat, unread, archived, .. } = e { Some((chat, unread, archived)) } else { None }).collect();
    assert!(flags.contains(&("b@s".into(), Some(2), Some(false))));
    assert!(flags.contains(&("a@s".into(), Some(0), Some(true))));

    let link = Link { url: "https://a.b/c".into(), title: "Title".into(), desc: "Desc".into(), hash: "h1".into(), thumb: vec![1, 2, 3] };
    save(&mut [Event::Message { chat: "a@s".into(), name: String::new(), row: Row { id: "lnk".into(), text: "https://a.b/c".into(), ts: 1, link: Some(link), ..Row::default() } }]);
    let previewed: Vec<_> = replay().filter_map(|e| if let Event::Message { row, .. } = e { Some(row) } else { None }).filter(|r| r.id == "lnk").collect();
    assert_eq!(previewed[0].link.as_ref().map(|l| (l.title.as_str(), l.hash.as_str())), Some(("Title", "h1")));
    save(&mut [Event::Message { chat: "a@s".into(), name: String::new(), row: Row { id: "poll".into(), kind: Kind::Poll, text: "Dessert?".into(), ts: 2, poll: Some(Poll { options: vec!["Gelato".into(), "Cake".into()], ..Poll::default() }), ..Row::default() } }]);
    let asked: Vec<_> = replay().filter_map(|e| if let Event::Message { row, .. } = e { Some(row) } else { None }).filter(|r| r.id == "poll").collect();
    assert_eq!(asked[0].poll.as_ref().map(|p| p.options.as_slice()), Some(&["Gelato".to_string(), "Cake".to_string()][..]));
    let react = |by: &str, emoji: &str| Event::Reaction { chat: "a@s".into(), id: "m60".into(), by: by.into(), emoji: emoji.into() };
    save(&mut [react("x", "up"), react("y", "up"), react("z", "heart")]);
    assert_eq!(tally("a@s", "m60"), [("up".to_string(), 2), ("heart".to_string(), 1)]);
    save(&mut [react("x", "heart"), react("y", "")]);
    assert_eq!(tally("a@s", "m60"), [("heart".to_string(), 2)]);
    let shown: Vec<_> = replay().filter_map(|e| if let Event::Message { row, .. } = e { Some(row) } else { None }).filter(|r| r.id == "m60").collect();
    assert_eq!(shown[0].reactions, [("heart".to_string(), 2)]);

    let media = Media { w: 640, h: 480, size: 9, mime: "image/jpeg".into(), hash: "ab12".into(), desc: vec![1, 2], thumb: vec![7, 7], cached: true };
    let row = Row { mine: false, kind: Kind::Image, id: "img".into(), text: "Photo".into(), ts: 5, pin: false, media: Some(media), state: State::None, ..Row::default() };
    save(&mut [Event::Message { chat: "c@s".into(), name: String::new(), row }]);
    let db = chats().unwrap();
    let stored: (u8, u32, u32, i64, String, String, Vec<u8>) = db.query_row("SELECT kind, w, h, size, mime, hash, desc FROM messages WHERE id = 'img'", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?))).unwrap();
    assert_eq!(stored, (Kind::Image as u8, 640, 480, 9, "image/jpeg".into(), "ab12".into(), vec![1, 2]));
    assert_eq!(db.query_row("SELECT bytes FROM thumbs WHERE hash = 'ab12'", [], |r| r.get::<_, Vec<u8>>(0)).unwrap(), vec![7, 7]);
    drop(db);

    crate::storage::db::forget();
    assert_eq!(replay().count(), 0);
}
