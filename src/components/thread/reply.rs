use blenderui::vlist::{ItemSource, List, PaintSink, Rect, Rgba, VecSource};

use super::embed::clip;
use super::mention::{name, resolve};
use super::person::legible;
use super::style::{plain as trimmed, reveal, Style, MINE};
use crate::backend::kind::Kind;
use crate::backend::model::ME;
use crate::backend::quote::Quote;
use crate::storage::media::{full, plain};

pub const PART: u32 = u32::MAX - 3_000;
pub const MIN: f32 = 240.0;
const PAD: f32 = 8.0;
const NAME: f32 = 16.0;
const LINE: f32 = 18.0;
const THUMB: f32 = 40.0;
const GAP: f32 = 4.0;
const SPACE: f32 = 4.0;

pub struct Reply {
    id: String,
    from: String,
    text: String,
    image: String,
}

pub fn reply(quote: Option<&Quote>) -> Option<Reply> {
    let quote = quote?;
    let media = quote.media.as_ref().filter(|_| matches!(quote.kind, Kind::Image | Kind::Sticker));
    let image = media.and_then(|m| full(&m.hash).or_else(|| m.cached.then(|| plain(&m.hash)).flatten())).unwrap_or_default();
    Some(Reply { id: quote.id.clone(), from: quote.from.clone(), text: quote.line(), image })
}

fn block(reply: &Reply) -> f32 {
    2.0 * PAD + NAME + if reply.image.is_empty() { LINE } else { SPACE + THUMB }
}

pub fn height(reply: &Reply) -> f32 {
    block(reply) + GAP
}

pub fn area(bubble: Rect, inset: f32, reply: &Reply, k: f32) -> Rect {
    Rect::new(bubble.x + inset * k, bubble.y + inset * k, bubble.w - 2.0 * inset * k, block(reply) * k)
}

pub fn draw(sink: &mut dyn PaintSink, at: Rect, reply: &Reply, k: f32, (ink, quiet, back): (Rgba, Rgba, Rgba)) {
    let (who, width) = (name(&reply.from), at.w - 2.0 * PAD * k);
    let tag = clip(sink, &who, 13.0 * k, width);
    sink.round(at, 12.0 * k, ink.opacity(0.08));
    for dx in [0.0, 0.4 * k] {
        sink.text(at.x + PAD * k + dx, at.y + (PAD + NAME / 2.0) * k, &tag, 13.0 * k, legible(&who, back));
    }
    if reply.image.is_empty() {
        let line = clip(sink, &resolve(&reply.text).0, 13.0 * k, width);
        sink.text(at.x + PAD * k, at.y + (PAD + NAME + LINE / 2.0) * k, &line, 13.0 * k, quiet);
    } else {
        sink.image(Rect::new(at.x + PAD * k, at.y + (PAD + NAME + SPACE) * k, THUMB * k, THUMB * k), &reply.image);
    }
}

fn locate(list: &List<VecSource, Style>, id: &str) -> Option<usize> {
    list.style.keys.iter().find_map(|(r, key)| (key == id).then_some(*r)).and_then(|r| list.source.index_of(r))
}

pub fn reach(list: &mut List<VecSource, Style>, id: String) -> Option<(String, usize)> {
    list.style.reach = Some(id);
    reached(list)
}

pub fn jump(i: usize, list: &mut List<VecSource, Style>) -> Option<(String, usize)> {
    let id = list.source.id_at(i).and_then(|r| list.style.replies.get(&r)).map(|r| r.id.clone())?;
    reach(list, id)
}

pub fn reached(list: &mut List<VecSource, Style>) -> Option<(String, usize)> {
    let id = list.style.reach.take()?;
    if let Some(at) = locate(list, &id) {
        reveal(list, at);
        return None;
    }
    list.style.reach = Some(id.clone());
    Some((id, list.source.len()))
}

pub fn target(i: usize, list: &List<VecSource, Style>, jid: &str) -> Option<Quote> {
    let (item, record) = (list.source.get(i)?, list.source.id_at(i)?);
    let text = trimmed(&item.text).to_string();
    let from = if item.sender == MINE { ME } else { list.style.names.get(&record).map_or(jid, |p| &p.from) };
    (!text.is_empty()).then(|| Quote { id: list.style.keys.get(&record).cloned().unwrap_or_default(), from: from.into(), kind: Kind::Text, text, media: None })
}
