use blenderui::vlist::{ItemSource, List, PaintSink, Rect, Rgba, VecSource};

use super::style::Style;
use crate::backend::dialog;

pub const PART: u32 = u32::MAX - 9_000;
const SIZE: f32 = 32.0;
const GAP: f32 = 8.0;
const ICON: f32 = 18.0;

impl Style {
    pub(super) fn kept(&self, record: u64) -> Option<&str> {
        let path = match (self.pictures.get(&record), self.documents.get(&record), self.audios.get(&record)) {
            (Some(picture), ..) => picture.path(),
            (_, Some(document), _) => document.path(),
            (.., Some(clip)) => clip.path(),
            _ => "",
        };
        (!path.is_empty()).then_some(path)
    }
}

pub fn area(bubble: Rect, mine: bool, k: f32) -> Rect {
    let size = SIZE * k;
    let x = if mine { bubble.x - GAP * k - size } else { bubble.x + bubble.w + GAP * k };
    Rect::new(x, bubble.y + (bubble.h - size) / 2.0, size, size)
}

pub fn draw(sink: &mut dyn PaintSink, at: Rect, back: Rgba) {
    sink.round(at, at.w / 2.0, back);
    let icon = ICON * at.w / SIZE;
    sink.image(Rect::new(at.x + (at.w - icon) / 2.0, at.y + (at.h - icon) / 2.0, icon, icon), "public/icons/download.svg");
}

pub fn act(i: usize, list: &List<VecSource, Style>) {
    if let Some(path) = list.source.id_at(i).and_then(|record| list.style.kept(record)) {
        dialog::save(path.into());
    }
}
