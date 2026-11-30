use std::time::UNIX_EPOCH;

use crate::utils;

#[derive(Clone)]
pub struct Attachment {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub modified: u64,
    pub caption: String,
}

impl Attachment {
    pub fn open(path: String) -> Self {
        let name = utils::file_name(&path);
        let meta = std::fs::metadata(&path).ok();
        let modified = meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        Self { path, name, size: meta.map_or(0, |m| m.len()), modified, caption: String::new() }
    }
}
