use std::ops::Range;

use blenderui::vlist::{PaintSink, Rect, Rgba};

use super::style::LINK;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Bold,
    Italic,
    Strike,
    Code,
    Mono,
    Link,
    Mention,
    Found,
    Quote,
    Bullet,
    Number,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub range: Range<usize>,
    pub style: Style,
}

const MARKS: [(u8, Style); 4] = [(b'*', Style::Bold), (b'_', Style::Italic), (b'~', Style::Strike), (b'`', Style::Code)];
const SCHEMES: [&str; 3] = ["https://", "http://", "www."];
const BULLET: &str = "\u{2022} ";
const DIM: f32 = 0.35;
const STRIKE: f32 = 0.0;
const UNDERLINE: f32 = 0.5;
const BOLD: f32 = 0.035;
const TRAILING: [char; 9] = ['.', ',', '!', '?', ';', ':', ')', ']', '}'];

fn links(marked: &[Span]) -> impl Iterator<Item = &Span> {
    marked.iter().filter(|s| s.style == Style::Link)
}

pub fn link<'a>(text: &'a str, marked: &[Span], nth: usize) -> Option<&'a str> {
    links(marked).nth(nth).map(|s| &text[s.range.start..s.range.end])
}

pub fn marked(text: &str, tags: &[(usize, usize)]) -> Vec<Span> {
    let mut found = spans(text);
    found.extend(tags.iter().map(|&(a, b)| Span { range: a..b, style: Style::Mention }));
    found
}

pub fn spans(text: &str) -> Vec<Span> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let line = at == 0 || text.as_bytes()[at - 1] == b'\n';
        let hit = line.then(|| prefix(rest)).flatten().map(|(len, style)| (len, style, len)).or_else(|| inline(text, at));
        at += match hit {
            Some((len, style, advance)) => {
                found.push(Span { range: at..at + len, style });
                advance
            }
            None => rest.chars().next().map_or(1, char::len_utf8),
        };
    }
    found
}

fn prefix(rest: &str) -> Option<(usize, Style)> {
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    match rest {
        _ if rest.starts_with("> ") => Some((2, Style::Quote)),
        _ if rest.starts_with("- ") || rest.starts_with("* ") => Some((2, Style::Bullet)),
        _ if digits > 0 && rest[digits..].starts_with(". ") => Some((digits + 2, Style::Number)),
        _ => None,
    }
}

fn inline(text: &str, at: usize) -> Option<(usize, Style, usize)> {
    let rest = &text[at..];
    if text[..at].chars().next_back().is_some_and(char::is_alphanumeric) {
        return None;
    }
    if SCHEMES.iter().any(|s| rest.starts_with(s)) {
        let word = &rest[..rest.find(char::is_whitespace).unwrap_or(rest.len())];
        let len = word.trim_end_matches(TRAILING).len();
        return Some((len, Style::Link, len));
    }
    if let Some(body) = rest.strip_prefix("```") {
        let len = body.find("```")? + 6;
        return Some((len, Style::Mono, len));
    }
    let (_, style) = MARKS.iter().find(|(mark, _)| *mark == rest.as_bytes()[0])?;
    rest[1..].chars().next().filter(|c| !c.is_whitespace())?;
    let len = closer(rest)? + 1;
    Some((len, *style, if *style == Style::Code { len } else { 1 }))
}

fn closer(rest: &str) -> Option<usize> {
    let mark = rest.as_bytes()[0];
    let line = rest.find('\n').unwrap_or(rest.len());
    (2..line).find(|&at| rest.as_bytes()[at] == mark && !rest[..at].ends_with(char::is_whitespace) && rest[at + 1..].chars().next().is_none_or(|c| !c.is_alphanumeric()))
}

const fn edge(style: Style) -> usize {
    match style {
        Style::Mono => 3,
        Style::Bold | Style::Italic | Style::Strike | Style::Code => 1,
        _ => 0,
    }
}

const fn dim(span: &Span, at: usize) -> bool {
    let edge = edge(span.style);
    matches!(span.style, Style::Quote | Style::Bullet | Style::Number) || (edge > 0 && (at < span.range.start + edge || at >= span.range.end - edge))
}

#[derive(Clone, Copy)]
pub struct Inks<'a> {
    pub text: Rgba,
    pub link: Rgba,
    pub shade: Rgba,
    pub needle: &'a str,
}

fn found(text: &str, needle: &str, within: Range<usize>) -> Vec<Span> {
    if needle.trim().is_empty() {
        return Vec::new();
    }
    within
        .filter(|&at| text.get(at..at + needle.len()).is_some_and(|s| s.eq_ignore_ascii_case(needle)))
        .map(|at| Span { range: at..at + needle.len(), style: Style::Found })
        .collect()
}

pub fn draw(sink: &mut dyn PaintSink, marked: &[Span], text: &str, line: &str, x: f32, cy: f32, size: f32, inks: &Inks) -> Vec<(Rect, u32)> {
    let Inks { text: ink, link, shade, needle } = *inks;
    let mut hot = Vec::new();
    let from = line.as_ptr() as usize - text.as_ptr() as usize;
    let to = from + line.len();
    let lit = found(text, needle, from..to);
    let here: Vec<&Span> = marked.iter().chain(&lit).filter(|s| s.range.start < to && s.range.end > from).collect();
    if here.is_empty() {
        sink.text(x, cy, line, size, ink);
        return hot;
    }
    let mut cuts = vec![from, to];
    for s in &here {
        let edge = edge(s.style);
        cuts.extend([s.range.start, s.range.start + edge, s.range.end - edge, s.range.end]);
    }
    cuts.retain(|c| (from..=to).contains(c));
    cuts.sort_unstable();
    cuts.dedup();
    let show = crate::prefs::MARKS.get();
    let mut x = x;
    for pair in cuts.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let on: Vec<&&Span> = here.iter().filter(|s| s.range.start <= a && b <= s.range.end).collect();
        let has = |style: Style| on.iter().any(|s| s.style == style);
        let marker = on.iter().find(|s| dim(s, a)).map(|s| s.style);
        let piece = &text[a..b];
        let width = sink.text_width(piece, size);
        if let Some(k) = on.iter().find(|s| s.style == Style::Link).and_then(|l| links(marked).position(|s| std::ptr::eq(s, **l))) {
            hot.push((Rect::new(x, cy - size * 0.7, width, size * 1.4), LINK + k as u32));
        }
        if let (Some(style), false) = (marker, show) {
            match style {
                Style::Quote => sink.fill(Rect::new(x - 6.0, cy - size * 0.6, 2.0, size * 1.2), shade.opacity(0.6)),
                Style::Bullet => {
                    sink.text(x, cy, BULLET, size, ink);
                    x += sink.text_width(BULLET, size);
                }
                Style::Number => {
                    sink.text(x, cy, piece, size, ink);
                    x += width;
                }
                _ => {}
            }
            continue;
        }
        let faded = marker.is_some();
        let colour = if faded { ink.opacity(DIM) } else if has(Style::Link) || has(Style::Mention) { link } else { ink };
        let colour = if has(Style::Found) { Rgba::new(0.0, 0.0, 0.0, 1.0) } else { colour };
        if has(Style::Found) {
            sink.round(Rect::new(x - 1.0, cy - size * 0.7, width + 2.0, size * 1.4), 3.0, Rgba::new(1.0, 0.82, 0.0, 0.55));
        }
        if !faded && (has(Style::Code) || has(Style::Mono)) {
            sink.round(Rect::new(x - 1.0, cy - size * 0.7, width + 2.0, size * 1.4), 3.0, shade.opacity(0.25));
        }
        sink.text(x, cy, piece, size, colour);
        if !faded && has(Style::Bold) {
            sink.text(x + size * BOLD, cy, piece, size, colour);
        }
        if !faded && has(Style::Strike) {
            sink.line((x, cy + size * STRIKE), (x + width, cy + size * STRIKE), colour, 1.0);
        }
        if has(Style::Link) {
            sink.line((x, cy + size * UNDERLINE), (x + width, cy + size * UNDERLINE), colour, 1.0);
        }
        x += width;
    }
    hot
}
