use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Write};
use std::sync::Mutex;

use image::ImageFormat;

use super::dir;

const MISSES: &str = "misses";
static FACES: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

pub fn face<T>(jid: &str, show: impl FnOnce(Option<&str>) -> T) -> T {
    let faces = FACES.lock();
    show(faces.as_ref().ok().and_then(|f| f.get(jid)).map(String::as_str).filter(|p| !p.is_empty()))
}

pub fn want(jid: &str) -> bool {
    let Ok(mut faces) = FACES.lock() else { return false };
    if faces.contains_key(jid) {
        return false;
    }
    let known = find(jid).map(|p| round(&p));
    let ask = known.is_none() && !missed(jid);
    faces.insert(jid.into(), known.unwrap_or_default());
    ask
}

struct Disk {
    files: BTreeMap<String, String>,
    missed: BTreeSet<String>,
}

static DISK: Mutex<Option<Disk>> = Mutex::new(None);

fn load() -> Disk {
    let files = std::fs::read_dir(dir("avatars")).into_iter().flatten().flatten().filter_map(|e| {
        let path = e.path();
        let name = path.file_name()?.to_str()?.strip_suffix(".jpg")?;
        Some((name.rsplit_once('.')?.0.to_owned(), path.to_string_lossy().into_owned()))
    });
    let missed = std::fs::read_to_string(dir("avatars").join(MISSES)).unwrap_or_default().lines().map(str::to_owned).collect();
    Disk { files: files.collect(), missed }
}

fn disk<T>(f: impl FnOnce(&mut Disk) -> T) -> Option<T> {
    Some(f(DISK.lock().ok()?.get_or_insert_with(load)))
}

pub fn alias(chat: &str, path: &str) {
    disk(|d| d.files.insert(chat.into(), path.into()));
}

pub fn find(chat: &str) -> Option<String> {
    disk(|d| d.files.get(chat).cloned()).flatten()
}

pub fn save(chat: &str, id: &str, bytes: &[u8]) -> Option<String> {
    let path = dir("avatars").join(format!("{chat}.{id}.jpg"));
    std::fs::write(path.with_extension("png"), circle(bytes)?).ok()?;
    std::fs::write(&path, bytes).ok()?;
    let found = path.to_string_lossy().into_owned();
    disk(|d| d.files.insert(chat.into(), found.as_str().into()));
    if let Ok(mut faces) = FACES.lock() {
        faces.insert(chat.into(), round(&found));
    }
    Some(found)
}

pub fn round(path: &str) -> String {
    path.replace(".jpg", ".png")
}

pub fn miss(chat: &str) {
    let file = std::fs::OpenOptions::new().create(true).append(true).open(dir("avatars").join(MISSES));
    let _ = file.and_then(|mut f| writeln!(f, "{chat}"));
    disk(|d| d.missed.insert(chat.into()));
}

pub fn missed(chat: &str) -> bool {
    disk(|d| d.missed.contains(chat)).unwrap_or(false)
}

fn circle(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let (cx, cy, r) = (w as f32 / 2.0, h as f32 / 2.0, w.min(h) as f32 / 2.0);
    for (x, y, p) in img.enumerate_pixels_mut() {
        let edge = (r - (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) + 0.5).clamp(0.0, 1.0);
        p.0[3] = (f32::from(p.0[3]) * edge) as u8;
    }
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png).ok()?;
    Some(out.into_inner())
}
