use std::sync::atomic::{AtomicU8, Ordering};

use crate::storage;

const UNKNOWN: u8 = 2;
static MARKS: AtomicU8 = AtomicU8::new(UNKNOWN);
static EMBED: AtomicU8 = AtomicU8::new(UNKNOWN);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Embed {
    Side,
    Top,
}

pub fn marks() -> bool {
    match MARKS.load(Ordering::Relaxed) {
        UNKNOWN => {
            let on = storage::root().join("marks").exists();
            MARKS.store(u8::from(on), Ordering::Relaxed);
            on
        }
        value => value == 1,
    }
}

pub fn set_marks(on: bool) {
    MARKS.store(u8::from(on), Ordering::Relaxed);
    let file = storage::root().join("marks");
    let _ = if on { std::fs::write(file, "") } else { std::fs::remove_file(file) };
}

pub fn embed() -> Embed {
    match EMBED.load(Ordering::Relaxed) {
        UNKNOWN => {
            let top = storage::root().join("embed").exists();
            EMBED.store(u8::from(top), Ordering::Relaxed);
            if top { Embed::Top } else { Embed::Side }
        }
        0 => Embed::Side,
        _ => Embed::Top,
    }
}

pub fn set_embed(kind: Embed) {
    let top = kind == Embed::Top;
    EMBED.store(u8::from(top), Ordering::Relaxed);
    let file = storage::root().join("embed");
    let _ = if top { std::fs::write(file, "") } else { std::fs::remove_file(file) };
}
