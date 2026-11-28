use std::sync::atomic::{AtomicU8, Ordering};

use crate::storage;

const UNKNOWN: u8 = 2;
static MARKS: AtomicU8 = AtomicU8::new(UNKNOWN);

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
