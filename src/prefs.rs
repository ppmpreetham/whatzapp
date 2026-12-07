use std::sync::atomic::{AtomicU8, Ordering};

use crate::storage;

const UNKNOWN: u8 = u8::MAX;
static EMBED: AtomicU8 = AtomicU8::new(UNKNOWN);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Embed {
    Side,
    Top,
}

pub struct Flag {
    name: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
    default: bool,
    parent: Option<&'static Self>,
    cell: AtomicU8,
}

impl Flag {
    const fn new(name: &'static str, label: &'static str, hint: &'static str, default: bool, parent: Option<&'static Self>) -> Self {
        Self { name, label, hint, default, parent, cell: AtomicU8::new(UNKNOWN) }
    }

    pub fn get(&self) -> bool {
        match self.cell.load(Ordering::Relaxed) {
            UNKNOWN => {
                let on = std::fs::read_to_string(storage::root().join(self.name)).map_or(self.default, |text| text.trim() != "0");
                self.cell.store(u8::from(on), Ordering::Relaxed);
                on
            }
            value => value == 1,
        }
    }

    pub fn locked(&self) -> bool {
        self.parent.is_some_and(|parent| !parent.get())
    }

    pub fn flip(&self) {
        let on = !self.get();
        self.cell.store(u8::from(on), Ordering::Relaxed);
        let _ = std::fs::write(storage::root().join(self.name), if on { "1" } else { "0" });
    }
}

macro_rules! flags {
    ($($id:ident: $name:literal, $label:literal, $hint:literal, $default:literal, $parent:expr;)*) => {
        $(pub static $id: Flag = Flag::new($name, $label, $hint, $default, $parent);)*
        pub static ALL: &[&Flag] = &[$(&$id),*];
    };
}

flags! {
    MARKS: "marks", "Show formatting marks", "Keep the *, _, ~ and ` characters visible around styled text.", false, None;
    LINKS: "links", "Show link previews", "Show a card with a link's title and picture when its message has one.", true, None;
    OTHERS: "others", "Show previews for links I didn't send", "Also show cards for links other people sent you.", true, Some(&LINKS);
    PEOPLE: "people", "Show people beside group messages", "Put a small picture or initial beside each person's messages in group chats.", true, None;
    GLIDE: "glide", "Glide the hover highlight", "Slide one highlight from chat to chat instead of fading each one.", false, None;
    SENDER: "sender", "Show who sent a group's last message", "Put the sender's name before the preview in the chat list.", true, None;
}

pub fn embed() -> Embed {
    match EMBED.load(Ordering::Relaxed) {
        UNKNOWN => {
            let top = std::fs::read_to_string(storage::root().join("embed")).is_ok_and(|text| text.trim() == "top");
            EMBED.store(u8::from(top), Ordering::Relaxed);
            if top { Embed::Top } else { Embed::Side }
        }
        0 => Embed::Side,
        _ => Embed::Top,
    }
}

pub fn set_embed(kind: Embed) {
    EMBED.store(kind as u8, Ordering::Relaxed);
    let _ = std::fs::write(storage::root().join("embed"), if kind == Embed::Top { "top" } else { "side" });
}
