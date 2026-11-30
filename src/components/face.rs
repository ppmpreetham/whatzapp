use blenderui::vlist::{PaintSink, Rect, Rgba};

use super::thread::tint;
use crate::utils;

pub fn draw(sink: &mut dyn PaintSink, at: Rect, name: &str, image: Option<&str>, size: f32) {
    if let Some(path) = image {
        sink.image(at, path);
        return;
    }
    sink.round(at, at.w / 2.0, tint(name));
    let letter = utils::initial(name);
    let width = sink.text_width(&letter, size);
    sink.text(at.x + (at.w - width) / 2.0, at.y + at.h / 2.0, &letter, size, Rgba::new(1.0, 1.0, 1.0, 1.0));
}
