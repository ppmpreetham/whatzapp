use std::path::{Path, PathBuf};

use arboard::Clipboard;
use image::RgbaImage;

use super::event::{emit, since_epoch, Event};

pub fn grab() {
    std::thread::spawn(|| {
        let Ok(mut board) = Clipboard::new() else { return };
        if board.get_text().is_ok_and(|text| !text.is_empty()) {
            return;
        }
        if let Ok(files) = board.get().file_list() {
            files.iter().for_each(|file| emit(Event::Picked(file.to_string_lossy().into_owned())));
            return;
        }
        let Ok(shot) = board.get_image() else { return };
        let Some(picture) = RgbaImage::from_raw(shot.width as u32, shot.height as u32, shot.bytes.into_owned()) else { return };
        let path = scratch().join(format!("image-{}.png", since_epoch().as_millis()));
        if picture.save(&path).is_ok() {
            emit(Event::Picked(path.to_string_lossy().into_owned()));
        }
    });
}

fn scratch() -> PathBuf {
    let dir = std::env::temp_dir().join("whatzapp");
    std::fs::create_dir_all(&dir).ok();
    dir
}

pub fn clear(path: &str) {
    if Path::new(path).starts_with(scratch()) {
        std::fs::remove_file(path).ok();
    }
}
