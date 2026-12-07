use image::imageops::{resize, FilterType};
use xcap::Monitor;

use crate::backend::call::Picture;

const WIDTH: u32 = 1280;

pub fn frame() -> Option<Picture> {
    let monitor = Monitor::all().ok()?.into_iter().find(|m| m.is_primary().unwrap_or(false))?;
    let shot = monitor.capture_image().ok()?;
    let width = shot.width().min(WIDTH) & !1;
    let height = (u64::from(shot.height()) * u64::from(width) / u64::from(shot.width())) as u32 & !1;
    Some(Picture { width, height, rgba: resize(&shot, width, height, FilterType::Triangle).into_raw() })
}
