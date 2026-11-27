use std::fmt::Write;
use std::ops::Range;

use blenderui::vlist::{ItemSource, Page, Record, VecSource, FLAG_HEADER};

const WORDS: [&str; 24] = [
    "ok", "yes", "see", "you", "tomorrow", "thanks", "that", "works", "for", "me", "lunch", "at", "noon", "call", "later", "sent", "the", "file",
    "good", "morning", "haha", "sure", "coming", "soon",
];
const RUN: usize = 3;
const AVG_BYTES: u64 = 110;

fn mix(a: u64, b: u64) -> u64 {
    let mut z = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_add(0x7F4A_7C15_9E37_79B9);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

pub struct Sample {
    chat: u64,
    len: usize,
    last_mine: usize,
}

impl Sample {
    pub fn new(chat: u64, len: usize) -> Self {
        let mine = |i: usize| mix(chat, (i / RUN) as u64) & 1 == 1;
        Self { chat, len, last_mine: (0..len).rev().find(|&i| mine(i)).unwrap_or(0) }
    }

    fn mine(&self, i: usize) -> bool {
        mix(self.chat, (i / RUN) as u64) & 1 == 1
    }

    pub fn text(&self, i: usize, out: &mut String) {
        let h = mix(self.chat, i as u64 ^ 0xA5A5);
        let _ = write!(out, "Chat {} #{}:", self.chat + 1, i + 1);
        for k in 0..1 + h % 24 {
            out.push(' ');
            out.push_str(WORDS[(mix(h, k) % WORDS.len() as u64) as usize]);
        }
    }
}

pub enum Source {
    Stored(VecSource),
    Sample(Sample),
}

impl Source {
    pub fn text_of(&self, i: usize) -> Option<String> {
        match self {
            Source::Stored(v) => v.get(i).map(|m| m.text.clone()),
            Source::Sample(s) => (i < s.len).then(|| {
                let mut text = String::new();
                s.text(i, &mut text);
                text
            }),
        }
    }
}

impl ItemSource for Source {
    fn len(&self) -> usize {
        match self {
            Source::Stored(v) => v.len(),
            Source::Sample(s) => s.len,
        }
    }

    fn version(&self) -> u64 {
        match self {
            Source::Stored(v) => v.version(),
            Source::Sample(_) => 0,
        }
    }

    fn bytes(&self, range: Range<usize>) -> u64 {
        match self {
            Source::Stored(v) => v.bytes(range),
            Source::Sample(s) => (range.end.min(s.len).saturating_sub(range.start)) as u64 * AVG_BYTES,
        }
    }

    fn fetch(&self, range: Range<usize>, page: &mut Page) {
        match self {
            Source::Stored(v) => v.fetch(range, page),
            Source::Sample(s) => {
                page.reset(range.start);
                let mut text = String::new();
                for i in range.start..range.end.min(s.len).max(range.start) {
                    text.clear();
                    s.text(i, &mut text);
                    let mine = s.mine(i);
                    let first = i == 0 || s.mine(i - 1) != mine;
                    let last = i + 1 == s.len || s.mine(i + 1) != mine;
                    let data = [u8::from(last), u8::from(mine && i == s.last_mine), 0, u8::from(i + 1 == s.len), 0, 0, 0, 0, 0];
                    page.push(&Record { id: i as u64 + 1, sender: u16::from(mine), flags: if first { FLAG_HEADER } else { 0 }, text: &text, data: &data, ..Record::new(0) });
                }
            }
        }
    }

    fn id_at(&self, i: usize) -> Option<u64> {
        match self {
            Source::Stored(v) => v.id_at(i),
            Source::Sample(s) => (i < s.len).then(|| i as u64 + 1),
        }
    }

    fn index_of(&self, id: u64) -> Option<usize> {
        match self {
            Source::Stored(v) => v.index_of(id),
            Source::Sample(s) => usize::try_from(id).ok().and_then(|id| id.checked_sub(1)).filter(|&i| i < s.len),
        }
    }
}
