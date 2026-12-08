use std::io::Cursor;

use image::{imageops, DynamicImage, ImageFormat};

use super::db::chats;
use super::dir;

fn file(name: String) -> std::path::PathBuf {
    dir("media").join(name)
}

fn thumbnail(name: String) -> std::path::PathBuf {
    dir("thumbnails").join(name)
}

pub fn full(hash: &str) -> Option<String> {
    let path = file(format!("{hash}.full.jpg"));
    path.exists().then(|| path.to_string_lossy().into_owned())
}

fn slot(hash: &str, name: &str) -> std::path::PathBuf {
    let name = std::path::Path::new(name).file_name().and_then(|n| n.to_str()).filter(|n| !n.is_empty()).unwrap_or("file");
    dir("files").join(hash).join(name)
}

pub fn kept(hash: &str, name: &str) -> Option<String> {
    let path = slot(hash, name);
    path.exists().then(|| path.to_string_lossy().into_owned())
}

pub fn keep(hash: &str, name: &str, bytes: &[u8]) -> Option<String> {
    let path = slot(hash, name);
    std::fs::create_dir_all(path.parent()?).ok()?;
    std::fs::write(&path, bytes).ok()?;
    Some(path.to_string_lossy().into_owned())
}

pub fn save(hash: &str, bytes: &[u8]) -> Option<String> {
    let path = file(format!("{hash}.full.jpg"));
    std::fs::write(&path, bytes).ok()?;
    Some(path.to_string_lossy().into_owned())
}

pub fn stored(hash: &str) -> Option<Vec<u8>> {
    chats().ok()?.query_row("SELECT bytes FROM thumbs WHERE hash = ?1", [hash], |r| r.get(0)).ok()
}

pub fn thumb(hash: &str) -> Option<String> {
    let path = thumbnail(format!("{hash}.blur.jpg"));
    if !path.exists() {
        std::fs::write(&path, soften(&stored(hash)?)?).ok()?;
    }
    Some(path.to_string_lossy().into_owned())
}

pub fn plain(hash: &str) -> Option<String> {
    let path = thumbnail(format!("{hash}.jpg"));
    if !path.exists() {
        std::fs::write(&path, stored(hash)?).ok()?;
    }
    Some(path.to_string_lossy().into_owned())
}

fn soften(bytes: &[u8]) -> Option<Vec<u8>> {
    let big = image::load_from_memory(bytes).ok()?.resize(240, 240, imageops::FilterType::Triangle).to_rgb8();
    let mut out = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(imageops::blur(&big, 8.0)).write_to(&mut out, ImageFormat::Jpeg).ok()?;
    Some(out.into_inner())
}
