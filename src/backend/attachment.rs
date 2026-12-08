use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use sha2::{Digest, Sha256};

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
    pub view: (String, String),
}

const LIMIT: u64 = 2 * 1024 * 1024 * 1024;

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
    pub const fn fits(&self) -> bool {
        self.size <= LIMIT
    }

    pub fn offer(path: String) {
        emit(Event::Picked(Self::open(path)));
    }

    fn open(path: String) -> Self {
        let name = utils::file_name(&path);
        let meta = std::fs::metadata(&path).ok();
        let modified = meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        let size = meta.map_or(0, |m| m.len());
        let out = scratch().join(format!("{}.png", utils::hex(&Sha256::digest(format!("{path}{size}{modified}")))));
        let mime = utils::mime(&name);
        let view = match mime.split('/').next() {
            _ if mime == "application/pdf" => pdf::shot(&path, &out).map(|()| (out.to_string_lossy().into_owned(), "image/png".into())),
            Some("image") => image::image_dimensions(&path).ok().map(|_| (path.clone(), mime)),
            Some("video") => Some((path.clone(), mime)),
            _ => None,
        };
        Self { path, name, size, modified, caption: String::new(), view: view.unwrap_or_default() }
    }
}
