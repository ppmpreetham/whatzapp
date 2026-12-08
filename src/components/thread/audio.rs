use std::time::{Duration, Instant};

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
pub const SEEK: u32 = u32::MAX - 6_000;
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
    from: f32,
    since: Instant,
}

impl Audio {
    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn arrived(&mut self, path: String) {
        self.path = path;
    }

    fn playing(&self) -> bool {
        self.sound.as_ref().is_some_and(|s| matches!(s.state(), VideoState::Playing | VideoState::Loading))
    }

    fn heard(&self) -> f32 {
        let Some(sound) = &self.sound else { return 0.0 };
        match sound.state() {
            VideoState::Playing => (self.from + self.since.elapsed().as_secs_f32()).max(sound.time().as_secs_f32()).min(self.total()),
            VideoState::Ended => self.total(),
            _ => self.from,
        }
    }

    fn jump(&mut self, to: f32) {
        self.from = to;
        self.since = Instant::now();
    }

    fn total(&self) -> f32 {
        self.sound.as_ref().and_then(Sound::duration).map_or(self.secs as f32, |d| d.as_secs_f32()).max(1.0)
    }
}

pub fn audio(media: Option<&Media>, kind: Kind) -> Option<Audio> {
    let media = media.filter(|m| kind == Kind::Audio && !m.hash.is_empty())?;
    Some(Audio { secs: media.w, path: kept(&media.hash, &media.name).unwrap_or_default(), wave: stored(&media.hash).unwrap_or_default(), sound: None, from: 0.0, since: Instant::now() })
}

fn clock(secs: f32) -> String {
    format!("{}:{:02}", secs as u32 / 60, secs as u32 % 60)
}

pub fn area(bubble: Rect, k: f32) -> Rect {
    Rect::new(bubble.x + PAD * k, bubble.y + PAD * k, bubble.w - 2.0 * PAD * k, BUTTON * k)
}

fn parts(at: Rect, k: f32) -> (Rect, Rect) {
    let button = Rect::new(at.x, at.y + at.h / 2.0 - BUTTON * k / 2.0, BUTTON * k, BUTTON * k);
    let left = button.x + button.w + GAP * k;
    (button, Rect::new(left, at.y + at.h / 2.0 - 16.0 * k, at.x + at.w - left, 24.0 * k))
}

pub fn hot(at: Rect, k: f32) -> [(Rect, u32); 2] {
    let (button, track) = parts(at, k);
    [(button, PART), (track, SEEK)]
}

pub fn draw(sink: &mut dyn PaintSink, at: Rect, clip: &Audio, k: f32, ink: Rgba, quiet: Rgba, accent: Rgba) {
    let (button, track) = parts(at, k);
    let mid = at.y + at.h / 2.0;
    sink.round(button, BUTTON * k / 2.0, accent);
    let icon = match (clip.path.is_empty(), clip.playing()) {
        (true, _) => "pull",
        (_, true) => "pause",
        _ => "play",
    };
    sink.image(Rect::new(button.x + (button.w - ICON * k) / 2.0, mid - ICON * k / 2.0, ICON * k, ICON * k), &format!("public/icons/audio/{icon}.svg"));
    let seen = clip.sound.as_ref().map(|_| clip.heard());
    let reach = (seen.unwrap_or(0.0) / clip.total()).min(1.0) * track.w;
    let line = track.y + track.h / 2.0;
    if clip.wave.is_empty() {
        sink.fill(Rect::new(track.x, line - k, track.w, 2.0 * k), ink.opacity(0.25));
        sink.fill(Rect::new(track.x, line - k, reach, 2.0 * k), ink);
    }
    let pitch = track.w / clip.wave.len().max(1) as f32;
    for (n, level) in clip.wave.iter().enumerate() {
        let tall = (f32::from(*level) / 100.0 * WAVE * k).max(3.0 * k);
        let lit = (n as f32 + 0.5) * pitch <= reach;
        sink.round(Rect::new(track.x + n as f32 * pitch, line - tall / 2.0, pitch * 0.55, tall), pitch * 0.275, if lit { ink } else { ink.opacity(0.5) });
    }
    sink.round(Rect::new(track.x + reach - 5.0 * k, line - 5.0 * k, 10.0 * k, 10.0 * k), 5.0 * k, WHITE);
    sink.text(track.x, mid + 12.0 * k, &clock(seen.unwrap_or_else(|| clip.total())), SMALL * k, quiet);
}

pub fn seek(i: usize, list: &mut List<VecSource, Style>, permille: u32) -> Option<f32> {
    let clip = list.source.id_at(i).and_then(|r| list.style.audios.get_mut(&r)).filter(|c| !c.path.is_empty())?;
    if clip.sound.is_none() {
        clip.sound = Sound::new(&clip.path);
    }
    let to = clip.total() * permille as f32 / 1000.0;
    clip.jump(to);
    clip.sound.iter().for_each(|s| s.seek(Duration::from_secs_f32(to)));
    Some(if clip.secs == 0 { UNKNOWN } else { clip.total() })
}

pub fn scrub(i: usize, list: &mut List<VecSource, Style>, x: f32) -> Option<f32> {
    let track = list.source.id_at(i).and_then(|r| list.style.track(r));
    seek(i, list, track.map(|t| (((x - t.x) / t.w).clamp(0.0, 1.0) * 1000.0) as u32)?)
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
    if clip.playing() {
        clip.from = clip.heard();
        clip.sound.iter().for_each(Sound::pause);
    } else {
        let ended = clip.sound.as_ref().is_some_and(|s| s.state() == VideoState::Ended);
        clip.jump(if ended { 0.0 } else { clip.from });
        match clip.sound.as_ref() {
            Some(sound) => sound.play(),
            None => clip.sound = Sound::new(&clip.path),
        }
    }
    let secs = if clip.secs == 0 { UNKNOWN } else { clip.total() };
    list.style.audios.iter_mut().filter(|(r, _)| **r != record).for_each(|(_, other)| {
        other.from = other.heard();
        other.sound.iter().for_each(Sound::pause);
    });
    Some(secs)
}
