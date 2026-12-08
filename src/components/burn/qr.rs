use std::sync::Arc;

use blenderui::prelude::*;
use qrcode::{Color, QrCode};

const SCALE: usize = 6;
const QUIET: usize = 4;

#[must_use]
pub fn qr_pixels(data: &str) -> Option<(Vec<u8>, usize)> {
    qr_scaled(data, |_| SCALE)
}

fn qr_scaled(data: &str, scale: impl FnOnce(usize) -> usize) -> Option<(Vec<u8>, usize)> {
    let code = QrCode::new(data.as_bytes()).ok()?;
    let modules = code.width();
    let scale = scale(modules + 2 * QUIET).max(1);
    let side = (modules + 2 * QUIET) * scale;

    let mut rgba = vec![255u8; side * side * 4];

    for (y, row) in code.to_colors().chunks_exact(modules).enumerate() {
        for (x, &color) in row.iter().enumerate() {
            if color == Color::Dark {
                for py in (y + QUIET) * scale..(y + QUIET + 1) * scale {
                    let start = (py * side + (x + QUIET) * scale) * 4;
                    for pixel in rgba[start..start + scale * 4].as_chunks_mut::<4>().0 {
                        pixel[..3].fill(0);
                    }
                }
            }
        }
    }

    Some((rgba, side))
}

#[component]
pub fn Qr(data: SharedString, size: f32) {
    let (rgba, side) = qr_scaled(&data, |cells| size as usize / cells).expect("qr data");
    let image = Image::from_rgba(side as u32, side as u32, &rgba).map(Arc::new).expect("qr image");
    rsx! { {img().w(px(side as f32)).h(px(side as f32)).rounded_lg().image(image)} }
}
