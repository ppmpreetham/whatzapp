use blenderui::vlist::{PaintSink, Rect, Rgba};

use super::embed::clip;
use super::mention;
use crate::backend::model::ME;
use crate::backend::poll::Poll;
use crate::components::face;
use crate::storage::avatars;

pub const WIDTH: f32 = 280.0;
pub const FOOT: f32 = 36.0;
pub const VOTES: u32 = u32::MAX;
pub const OPTION: u32 = u32::MAX - 1_000;
const ROW: f32 = 48.0;
const DOT: f32 = 20.0;
const INDENT: f32 = 32.0;
const BAR: f32 = 6.0;
const FONT: f32 = 14.0;
const FACE: f32 = 18.0;
const WHITE: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);

pub struct Inks {
    pub text: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    pub link: Rgba,
}

pub fn rows(poll: &Poll) -> f32 {
    poll.options.len() as f32 * ROW
}

pub fn height(poll: &Poll) -> f32 {
    rows(poll) + FOOT
}

pub fn draw(sink: &mut dyn PaintSink, at: Rect, poll: &Poll, k: f32, inks: &Inks) -> Vec<(Rect, u32)> {
    let mut hot = Vec::new();
    let peak = poll.votes.iter().map(Vec::len).max().unwrap_or(0).max(1) as f32;
    for (i, name) in poll.options.iter().enumerate() {
        let voters = poll.votes.get(i).map_or(&[][..], Vec::as_slice);
        let (y, right) = (at.y + i as f32 * ROW * k, at.x + at.w);
        hot.push((Rect::new(at.x, y, at.w, ROW * k), OPTION + i as u32));
        let dot = Rect::new(at.x, y + 2.0 * k, DOT * k, DOT * k);
        if poll.mine(i) {
            sink.round(dot, DOT * k / 2.0, inks.accent);
            sink.line((dot.x + 5.5 * k, dot.y + 10.5 * k), (dot.x + 9.0 * k, dot.y + 14.0 * k), WHITE, 2.0 * k);
            sink.line((dot.x + 9.0 * k, dot.y + 14.0 * k), (dot.x + 15.0 * k, dot.y + 6.0 * k), WHITE, 2.0 * k);
        } else {
            sink.ring(dot, DOT * k / 2.0, inks.muted, 1.5 * k);
        }
        let mut left = right;
        if !voters.is_empty() {
            let count = voters.len().to_string();
            left -= sink.text_width(&count, 12.0 * k);
            sink.text(left, y + 12.0 * k, &count, 12.0 * k, inks.muted);
            left -= 6.0 * k;
        }
        let others: Vec<&String> = voters.iter().filter(|v| *v != ME).take(2).collect();
        for (n, jid) in others.iter().enumerate() {
            let face_at = Rect::new(left - FACE * k - n as f32 * 12.0 * k, y + 3.0 * k, FACE * k, FACE * k);
            avatars::face(jid, |path| face::draw(sink, face_at, &mention::name(jid), path, 9.0 * k));
        }
        let room = left - if others.is_empty() { 0.0 } else { FACE * k + (others.len() - 1) as f32 * 12.0 * k + 6.0 * k } - (at.x + INDENT * k);
        let label = clip(sink, name, FONT * k, room);
        sink.text(at.x + INDENT * k, y + 12.0 * k, &label, FONT * k, inks.text);
        let track = Rect::new(at.x + INDENT * k, y + 30.0 * k, at.w - INDENT * k, BAR * k);
        sink.round(track, BAR * k / 2.0, inks.text.opacity(0.15));
        if !voters.is_empty() {
            sink.round(Rect::new(track.x, track.y, track.w * voters.len() as f32 / peak, track.h), BAR * k / 2.0, inks.accent);
        }
    }
    hot
}

pub fn foot(sink: &mut dyn PaintSink, at: Rect, k: f32, inks: &Inks) {
    sink.fill(Rect::new(at.x, at.y, at.w, 1.0), inks.muted.opacity(0.25));
    let width = sink.text_width("View votes", FONT * k);
    sink.text(at.x + (at.w - width) / 2.0, at.y + at.h / 2.0, "View votes", FONT * k, inks.link);
}
