use blenderui::vlist::Rgba;

fn hash(name: &str) -> u32 {
    name.bytes().fold(5381, |h, b| h.wrapping_mul(33) ^ u32::from(b))
}

pub struct Person {
    pub name: String,
    pub from: String,
}

pub fn run(mine: bool, by: &str) -> u16 {
    match (mine, by.is_empty()) {
        (true, _) => 1,
        (false, true) => 0,
        (false, false) => 2 + (hash(by) % 60_000) as u16,
    }
}

#[must_use]
pub fn tint(name: &str) -> Rgba {
    let hue = (hash(name) % 360) as f32 / 60.0;
    let channel = |n: f32| {
        let k = (n + hue) % 6.0;
        0.65 - 0.65 * 0.45 * k.min(4.0 - k).clamp(0.0, 1.0)
    };
    Rgba::new(channel(5.0), channel(3.0), channel(1.0), 1.0)
}

fn luminance(c: Rgba) -> f32 {
    let linear = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
}

fn contrast(a: Rgba, b: Rgba) -> f32 {
    let (hi, lo) = (luminance(a).max(luminance(b)), luminance(a).min(luminance(b)));
    (hi + 0.05) / (lo + 0.05)
}

#[must_use]
pub fn legible(name: &str, back: Rgba) -> Rgba {
    let (base, end) = (tint(name), if luminance(back) < 0.5 { 1.0 } else { 0.0 });
    let mix = |t: f32| Rgba::new(base.r + (end - base.r) * t, base.g + (end - base.g) * t, base.b + (end - base.b) * t, 1.0);
    (0..=10).map(|i| mix(i as f32 / 10.0)).find(|c| contrast(*c, back) >= 4.5).unwrap_or_else(|| mix(1.0))
}

#[must_use]
pub fn swatch(name: &str) -> String {
    let c = tint(name);
    format!("background-color:rgb({},{},{})", (c.r * 255.0) as u8, (c.g * 255.0) as u8, (c.b * 255.0) as u8)
}
