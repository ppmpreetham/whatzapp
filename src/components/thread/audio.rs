use blenderui::vlist::{ItemSource, List, PaintSink, Rect, Rgba, VecSource};
use blenderui::{Sound, VideoState};

use super::style::{Style, SMALL};
use crate::backend::event;
use crate::backend::kind::Kind;
use crate::backend::media::Media;
use crate::storage::media::{kept, stored};

pub const HEIGHT: f32 = PAD + BUTTON + PAD;
pub const STAMP: f32 = PAD + SMALL / 2.0;
pub const PART: u32 = u32::MAX - 4_000;
const PAD: f32 = 12.0;
const BUTTON: f32 = 40.0;
const GAP: f32 = 12.0;
const ICON: f32 = 20.0;
const WAVE: f32 = 26.0;
const WHITE: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);

pub struct Audio {
    secs: u32,
    path: String,
    wave: Vec<u8>,
    sound: Option<Sound>,
}

impl Audio {
    pub fn arrived(&mut self, path: String) {
        self.path = path;
    }

    fn playing(&self) -> bool {
        self.sound.as_ref().is_some_and(|s| matches!(s.state(), VideoState::Playing | VideoState::Loading))
    }

    fn total(&self) -> f32 {
        self.sound.as_ref().and_then(Sound::duration).map_or(self.secs as f32, |d| d.as_secs_f32()).max(1.0)
    }
}

pub fn audio(media: Option<&Media>, kind: Kind) -> Option<Audio> {
    let media = media.filter(|m| kind == Kind::Audio && !m.hash.is_empty())?;
    Some(Audio { secs: media.w, path: kept(&media.hash, &media.name).unwrap_or_default(), wave: stored(&media.hash).unwrap_or_default(), sound: None })
}

fn clock(secs: f32) -> String {
    format!("{}:{:02}", secs as u32 / 60, secs as u32 % 60)
}

pub fn area(bubble: Rect, k: f32) -> Rect {
    Rect::new(bubble.x + PAD * k, bubble.y + PAD * k, bubble.w - 2.0 * PAD * k, BUTTON * k)
}

pub fn draw(sink: &mut dyn PaintSink, at: Rect, clip: &Audio, k: f32, ink: Rgba, quiet: Rgba, accent: Rgba) {
    let mid = at.y + at.h / 2.0;
    let button = Rect::new(at.x, mid - BUTTON * k / 2.0, BUTTON * k, BUTTON * k);
    sink.round(button, BUTTON * k / 2.0, accent);
    let icon = match (clip.path.is_empty(), clip.playing()) {
        (true, _) => "pull",
        (_, true) => "pause",
        _ => "play",
    };
    sink.image(Rect::new(button.x + (button.w - ICON * k) / 2.0, mid - ICON * k / 2.0, ICON * k, ICON * k), &format!("public/icons/audio/{icon}.svg"));
    let (x, width) = (button.x + button.w + GAP * k, at.x + at.w - button.x - button.w - GAP * k);
    let seen = clip.sound.as_ref().map(|s| s.time().as_secs_f32());
    let reach = (seen.unwrap_or(0.0) / clip.total()).min(1.0) * width;
    let line = mid - 4.0 * k;
    if clip.wave.is_empty() {
        sink.fill(Rect::new(x, line - k, width, 2.0 * k), ink.opacity(0.25));
        sink.fill(Rect::new(x, line - k, reach, 2.0 * k), ink);
    }
    let pitch = width / clip.wave.len().max(1) as f32;
    for (n, level) in clip.wave.iter().enumerate() {
        let tall = (f32::from(*level) / 100.0 * WAVE * k).max(3.0 * k);
        let lit = (n as f32 + 0.5) * pitch <= reach;
        sink.round(Rect::new(x + n as f32 * pitch, line - tall / 2.0, pitch * 0.55, tall), pitch * 0.275, if lit { ink } else { ink.opacity(0.4) });
    }
    sink.round(Rect::new(x + reach - 5.0 * k, line - 5.0 * k, 10.0 * k, 10.0 * k), 5.0 * k, WHITE);
    sink.text(x, mid + 12.0 * k, &clock(seen.unwrap_or(clip.total())), SMALL * k, quiet);
}

const UNKNOWN: f32 = 600.0;

pub fn listen(i: usize, list: &mut List<VecSource, Style>, jid: &str) -> Option<f32> {
    let record = list.source.id_at(i)?;
    let id = list.style.keys.get(&record)?.clone();
    let clip = list.style.audios.get_mut(&record)?;
    if clip.path.is_empty() {
        event::download(jid, &id);
        return None;
    }
    match clip.sound.as_ref() {
        Some(sound) if clip.playing() => sound.pause(),
        Some(sound) => sound.play(),
        None => clip.sound = Sound::new(&clip.path),
    }
    let secs = if clip.secs == 0 { UNKNOWN } else { clip.total() };
    list.style.audios.iter().filter(|(r, _)| **r != record).for_each(|(_, other)| other.sound.iter().for_each(Sound::pause));
    Some(secs)
}
