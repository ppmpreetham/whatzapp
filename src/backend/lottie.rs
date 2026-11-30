use std::io::{Cursor, Read};

use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, Frame, RgbaImage};
use rasterlottie::{Animation, RenderConfig, Renderer, Rgba8};

const MAX_JSON: u64 = 2 * 1024 * 1024;
const MAX_SIDE: u32 = 1024;
const MAX_SECONDS: f32 = 15.0;
const MAX_FPS: f32 = 24.0;
const MAX_FRAMES: usize = 72;
const OUTPUT: f32 = 320.0;

pub fn sealed(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK")
}

fn json(bytes: &[u8]) -> Option<String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).ok()?;
    let at = zip.file_names().position(|n| n.is_ok_and(|n| n.ends_with(".json") && !n.contains("metadata") && !n.contains("trust_token")))?;
    let mut text = String::new();
    zip.by_index(at).ok()?.take(MAX_JSON).read_to_string(&mut text).ok()?;
    Some(text)
}

fn straight(p: &[u8]) -> [u8; 4] {
    let a = u32::from(p[3]);
    let lift = |c: u8| (u32::from(c) * 255).checked_div(a).map_or(0, |v| v.min(255) as u8);
    [lift(p[0]), lift(p[1]), lift(p[2]), p[3]]
}

pub fn gif(bytes: &[u8]) -> Option<Vec<u8>> {
    let animation = Animation::from_json_str(&json(bytes)?).ok()?;
    let seconds = animation.duration_seconds();
    let sane = animation.width > 0 && animation.height > 0 && animation.width <= MAX_SIDE && animation.height <= MAX_SIDE && animation.frame_rate > 0.0 && seconds > 0.0 && seconds <= MAX_SECONDS;
    if !sane {
        return None;
    }
    let prepared = Renderer::default().prepare(&animation).ok()?;
    let config = RenderConfig::new(Rgba8::TRANSPARENT, (OUTPUT / animation.width.max(animation.height) as f32).min(1.0));
    let count = ((seconds * animation.frame_rate.min(MAX_FPS)).ceil() as usize).clamp(1, MAX_FRAMES);
    let delay = Delay::from_numer_denom_ms((seconds * 1000.0 / count as f32).max(20.0) as u32, 1);
    let mut out = Vec::new();
    let mut encoder = GifEncoder::new(&mut out);
    encoder.set_repeat(Repeat::Infinite).ok()?;
    for i in 0..count {
        let raster = prepared.render_frame(animation.in_point + i as f32 * animation.duration_frames() / count as f32, config).ok()?;
        let straight: Vec<u8> = raster.pixels.as_chunks::<4>().0.iter().flat_map(|pixel| straight(pixel)).collect();
        encoder.encode_frame(Frame::from_parts(RgbaImage::from_raw(raster.width, raster.height, straight)?, 0, 0, delay)).ok()?;
    }
    drop(encoder);
    Some(out)
}
