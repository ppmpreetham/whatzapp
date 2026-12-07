use std::time::Duration;

use arboard::Clipboard;
use image::RgbaImage;

use super::attachment::{scratch, Attachment};
use super::event::since_epoch;

pub fn grab() {
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(60));
        let Ok(mut board) = Clipboard::new() else { return };
        if board.get_text().is_ok_and(|text| !text.is_empty()) {
            return;
        }
        if let Ok(files) = board.get().file_list() {
            files.iter().for_each(|file| Attachment::offer(file.to_string_lossy().into_owned()));
            return;
        }
        let Ok(shot) = board.get_image() else { return };
        let Some(picture) = RgbaImage::from_raw(shot.width as u32, shot.height as u32, shot.bytes.into_owned()) else { return };
        let path = scratch().join(format!("image-{}.png", since_epoch().as_millis()));
        if picture.save(&path).is_ok() {
            Attachment::offer(path.to_string_lossy().into_owned());
        }
    });
}
