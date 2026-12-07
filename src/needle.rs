use std::sync::{Mutex, MutexGuard, PoisonError};

static NEEDLE: Mutex<String> = Mutex::new(String::new());

fn held() -> MutexGuard<'static, String> {
    NEEDLE.lock().unwrap_or_else(PoisonError::into_inner)
}

#[must_use]
pub fn get() -> String {
    held().clone()
}

pub fn set(text: &str) {
    let mut needle = held();
    needle.clear();
    needle.push_str(text);
}
