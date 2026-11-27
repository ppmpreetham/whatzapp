use std::io::{Cursor, Write};

use image::ImageFormat;

use super::dir;

const MISSES: &str = "misses";

pub fn find(chat: &str) -> Option<String> {
    let prefix = format!("{chat}.");
    let found = std::fs::read_dir(dir("avatars")).ok()?.flatten().map(|e| e.path()).find(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(&prefix) && n.ends_with(".jpg")));
    found.map(|p| p.to_string_lossy().into_owned())
}

pub fn save(chat: &str, id: &str, bytes: &[u8]) -> Option<String> {
    let path = dir("avatars").join(format!("{chat}.{id}.jpg"));
    std::fs::write(path.with_extension("png"), circle(bytes)?).ok()?;
    std::fs::write(&path, bytes).ok()?;
    Some(path.to_string_lossy().into_owned())
}

pub fn round(path: &str) -> String {
    path.replace(".jpg", ".png")
}

pub fn miss(chat: &str) {
    let file = std::fs::OpenOptions::new().create(true).append(true).open(dir("avatars").join(MISSES));
    let _ = file.and_then(|mut f| writeln!(f, "{chat}"));
}

pub fn missed(chat: &str) -> bool {
    std::fs::read_to_string(dir("avatars").join(MISSES)).is_ok_and(|s| s.lines().any(|l| l == chat))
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
