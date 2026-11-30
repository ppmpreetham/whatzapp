use blenderui::vlist::{PaintSink, Rect, Rgba};

use crate::backend::link::Link;
use crate::prefs::{self, Embed as Layout};
use crate::storage::media::plain;

pub const CARD: f32 = 280.0;
const SIDE: f32 = 88.0;
const PHOTO: f32 = 150.0;
const TOP: f32 = 234.0;
const BOLD: f32 = 0.03;

pub struct Embed {
    title: String,
    desc: String,
    domain: String,
    thumb: String,
}

pub fn embed(link: Option<&Link>) -> Option<Embed> {
    let link = link?;
    let thumb = if link.hash.is_empty() { None } else { plain(&link.hash) };
    Some(Embed { title: link.title.clone(), desc: link.desc.clone(), domain: domain(&link.url), thumb: thumb.unwrap_or_default() })
}

fn domain(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.trim_start_matches("www.").split('/').next().unwrap_or_default().to_string()
}

pub(super) fn clip(sink: &mut dyn PaintSink, text: &str, size: f32, width: f32) -> String {
    if sink.text_width(text, size) <= width {
        return text.to_string();
    }
    let mut kept = text.to_string();
    while !kept.is_empty() && sink.text_width(&format!("{kept}\u{2026}"), size) > width {
        kept.pop();
    }
    format!("{kept}\u{2026}")
}

fn wrap(sink: &mut dyn PaintSink, text: &str, size: f32, width: f32, most: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    let mut words = text.split_whitespace();
    while let Some(word) = words.next() {
        let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if line.is_empty() || sink.text_width(&next, size) <= width {
            line = next;
        } else if lines.len() + 1 == most {
            line = std::iter::once(next).chain(words.by_ref().map(str::to_string)).collect::<Vec<_>>().join(" ");
            break;
        } else {
            lines.push(std::mem::replace(&mut line, word.to_string()));
        }
    }
    lines.push(line);
    lines.iter().map(|l| clip(sink, l, size, width)).collect()
}

impl Embed {
    pub fn height(&self) -> f32 {
        match prefs::embed() {
            Layout::Side => SIDE,
            Layout::Top => TOP,
        }
    }

    pub fn draw(&self, sink: &mut dyn PaintSink, at: Rect, k: f32, ink: Rgba, muted: Rgba) {
        sink.round(at, 8.0 * k, ink.opacity(0.07));
        let (photo, text) = match prefs::embed() {
            Layout::Side => (Rect::new(at.x, at.y, SIDE * k, at.h), Rect::new(at.x + (SIDE + 10.0) * k, at.y, at.w - (SIDE + 18.0) * k, at.h)),
            Layout::Top => (Rect::new(at.x, at.y, at.w, PHOTO * k), Rect::new(at.x + 10.0 * k, at.y + PHOTO * k, at.w - 20.0 * k, at.h - PHOTO * k)),
        };
        if self.thumb.is_empty() {
            sink.fill(photo, muted.opacity(0.2));
        } else {
            sink.image(photo, &self.thumb);
        }
        let mut y = text.y + 16.0 * k;
        for line in wrap(sink, &self.title, 14.0 * k, text.w, 2) {
            sink.text(text.x, y, &line, 14.0 * k, ink);
            sink.text(text.x + 14.0 * k * BOLD, y, &line, 14.0 * k, ink);
            y += 17.0 * k;
        }
        let desc = clip(sink, &self.desc, 13.0 * k, text.w);
        sink.text(text.x, text.y + 52.0 * k, &desc, 13.0 * k, muted);
        sink.text(text.x, text.y + 71.0 * k, &self.domain, 12.0 * k, muted);
    }
}

#[cfg(test)]
mod tests {
    use super::domain;

    #[test]
    fn it_shows_only_the_host() {
        assert_eq!(domain("https://www.techpp.com/2024/whatsapp-fix/"), "techpp.com");
        assert_eq!(domain("http://amprandom.blogspot.com/2016/12/x.html"), "amprandom.blogspot.com");
        assert_eq!(domain("example.org"), "example.org");
    }
}
