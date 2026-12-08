use blenderui::vlist::{ItemSource, List, VecSource};

macro_rules! rows {
    ($painter:ty, $font:expr, $line:expr, $row:expr) => {
        impl blenderui::vlist::Measurer for $painter {
            fn font_size(&self) -> f32 {
                $font
            }

            fn line_height(&self) -> f32 {
                $line
            }

            fn wrap_width(&self, _: &blenderui::vlist::Record<'_>, _: f32) -> f32 {
                1.0e6
            }

            fn chrome(&self, _: &blenderui::vlist::Record<'_>) -> f32 {
                $row - $line
            }
        }
    };
}

pub(crate) use rows;

pub fn clear<S: blenderui::vlist::ItemPainter + blenderui::vlist::Measurer>(list: &mut List<VecSource, S>) {
    let count = list.source.len();
    let bytes = list.source.drain_front(count);
    list.view.removed(0, count, bytes);
}
