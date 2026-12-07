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

pub fn turn(picture: &mut Picture, quarters: u8) {
    let (w, h) = (picture.width as usize, picture.height as usize);
    let pixels = picture.rgba.as_chunks::<4>().0;
    let mut out = vec![[0u8; 4]; pixels.len()];
    match quarters & 3 {
        0 => return,
        1 => (0..h).for_each(|y| (0..w).for_each(|x| out[(w - 1 - x) * h + y] = pixels[y * w + x])),
        2 => out.iter_mut().zip(pixels.iter().rev()).for_each(|(o, p)| *o = *p),
        _ => (0..h).for_each(|y| (0..w).for_each(|x| out[x * h + (h - 1 - y)] = pixels[y * w + x])),
    }
    if quarters & 1 == 1 {
        (picture.width, picture.height) = (picture.height, picture.width);
    }
    picture.rgba = out.into_flattened();
}
