use crate::backend::call::{Filter, Picture};

pub fn apply(filter: Filter, picture: &mut Picture) {
    match filter {
        Filter::Normal => {}
        Filter::Gray => tint(picture, |[r, g, b]| {
            let y = (r * 77 + g * 150 + b * 29) >> 8;
            [y, y, y]
        }),
        Filter::Sepia => tint(picture, |[r, g, b]| [(r * 101 + g * 197 + b * 48) >> 8, (r * 89 + g * 176 + b * 43) >> 8, (r * 70 + g * 137 + b * 34) >> 8]),
        Filter::Invert => tint(picture, |c| c.map(|v| 255 - v)),
        Filter::Mirror => {
            for row in picture.rgba.chunks_exact_mut(picture.width as usize * 4) {
                row.as_chunks_mut::<4>().0.reverse();
            }
        }
    }
}

fn tint(picture: &mut Picture, map: impl Fn([u32; 3]) -> [u32; 3]) {
    for pixel in picture.rgba.as_chunks_mut::<4>().0 {
        let out = map([pixel[0].into(), pixel[1].into(), pixel[2].into()]);
        pixel[..3].copy_from_slice(&out.map(|v| v.min(255) as u8));
    }
}
