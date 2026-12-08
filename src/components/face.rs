use std::borrow::Cow;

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

pub fn fit<'a>(sink: &mut dyn PaintSink, text: &'a str, size: f32, room: f32) -> Cow<'a, str> {
    if sink.text_width(text, size) <= room {
        Cow::Borrowed(text)
    } else {
        let cut = |k: usize| text.char_indices().nth(k).map_or(text.len(), |(i, _)| i);
        let (mut lo, mut hi) = (0, text.chars().count());
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            if sink.text_width(&format!("{}…", &text[..cut(mid)]), size) <= room {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        Cow::Owned(format!("{}…", &text[..cut(lo)]))
    }
}
