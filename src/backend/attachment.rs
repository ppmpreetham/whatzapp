use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use super::event::{emit, Event};
use super::pdf;
use crate::utils;

#[derive(Clone)]
pub struct Attachment {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub modified: u64,
    pub caption: String,
    pub shot: Option<String>,
}

pub fn scratch() -> PathBuf {
    let dir = std::env::temp_dir().join("whatzapp");
    std::fs::create_dir_all(&dir).ok();
    dir
}

pub fn clear(path: &str) {
    if Path::new(path).starts_with(scratch()) {
        std::fs::remove_file(path).ok();
    }
}

impl Attachment {
    pub fn offer(path: String) {
        emit(Event::Picked(Self::open(path)));
    }

    fn open(path: String) -> Self {
        let name = utils::file_name(&path);
        let meta = std::fs::metadata(&path).ok();
        let modified = meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        let size = meta.map_or(0, |m| m.len());
        let out = scratch().join(format!("{name}-{size}-{modified}.png"));
        let shot = (utils::mime(&name) == "application/pdf").then(|| pdf::shot(&path, &out).map(|()| out.to_string_lossy().into_owned())).flatten();
        Self { path, name, size, modified, caption: String::new(), shot }
    }

    #[must_use]
    pub fn view(&self) -> (String, String) {
        self.shot.as_ref().map_or_else(|| (self.path.clone(), utils::mime(&self.name)), |shot| (shot.clone(), "image/png".into()))
    }
}
