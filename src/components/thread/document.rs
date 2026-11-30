use blenderui::vlist::{ItemSource, List, PaintSink, Rect, Rgba, VecSource};

use super::embed::clip;
use super::style::{Style, SMALL};
use crate::backend::event;
use crate::backend::kind::Kind;
use crate::backend::media::Media;
use crate::storage::media::kept;
use crate::utils;

pub const HEIGHT: f32 = PAD + TILE + PAD;
pub const END: f32 = PAD + TILE + HANG + 3.0;
pub const STAMP: f32 = PAD + SMALL / 2.0;
pub const PART: u32 = u32::MAX - 2_000;
const PAD: f32 = 12.0;
const TILE: f32 = 56.0;
const HANG: f32 = 7.0;
const PILL_H: f32 = 15.0;
const ICON: f32 = 22.0;
const GAP: f32 = 10.0;
const PILL: Rgba = Rgba::new(0.2, 0.25, 0.33, 1.0);
const WHITE: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);

struct Look {
    exts: &'static [&'static str],
    icon: &'static str,
}

const LOOKS: [Look; 6] = [
    Look { exts: &["pdf"], icon: "pdf" },
    Look { exts: &["doc", "docx", "odt", "rtf"], icon: "word" },
    Look { exts: &["xls", "xlsx", "ods", "csv"], icon: "excel" },
    Look { exts: &["ppt", "pptx", "odp"], icon: "powerpoint" },
    Look { exts: &["zip", "rar", "7z", "tar", "gz"], icon: "zip" },
    Look { exts: &["txt", "md", "log"], icon: "text" },
];
const OTHER: Look = Look { exts: &[], icon: "file" };

pub struct Document {
    name: String,
    ext: String,
    size: u64,
    path: String,
}

impl Document {
    pub fn arrived(&mut self, path: String) {
        self.path = path;
    }

    fn look(&self) -> &'static Look {
        LOOKS.iter().find(|l| l.exts.iter().any(|e| e.eq_ignore_ascii_case(&self.ext))).unwrap_or(&OTHER)
    }
}

pub fn document(media: Option<&Media>, kind: Kind) -> Option<Document> {
    let media = media.filter(|m| kind == Kind::Document && !m.hash.is_empty())?;
    let ext = std::path::Path::new(&media.name).extension().and_then(|e| e.to_str()).unwrap_or_default().to_uppercase();
    Some(Document { name: media.name.clone(), ext, size: media.size, path: kept(&media.hash, &media.name).unwrap_or_default() })
}

fn human(bytes: u64) -> String {
    match bytes {
        b if b >= 1 << 30 => format!("{:.1} GB", b as f64 / f64::from(1 << 30)),
        b if b >= 1 << 20 => format!("{:.1} MB", b as f64 / f64::from(1 << 20)),
        b => format!("{} KB", b.div_ceil(1 << 10)),
    }
}

fn fold(sink: &mut dyn PaintSink, text: &str, size: f32, width: f32) -> Vec<String> {
    let cut = text.char_indices().map(|(i, c)| i + c.len_utf8()).take_while(|&end| sink.text_width(&text[..end], size) <= width).last();
    match cut.filter(|&end| end < text.len()) {
        Some(end) => vec![text[..end].to_string(), clip(sink, &text[end..], size, width)],
        None => vec![text.to_string()],
    }
}

pub fn area(bubble: Rect, k: f32) -> Rect {
    Rect::new(bubble.x + PAD * k, bubble.y + PAD * k, bubble.w - 2.0 * PAD * k, TILE * k)
}

pub fn draw(sink: &mut dyn PaintSink, at: Rect, doc: &Document, k: f32, ink: Rgba, quiet: Rgba, gutter: Option<f32>) {
    let (look, ext) = (doc.look(), &doc.ext);
    let mid = at.y + at.h / 2.0;
    let tile = Rect::new(at.x, at.y, TILE * k, TILE * k);
    sink.round(tile, 12.0 * k, ink.opacity(0.1));
    sink.image(Rect::new(tile.x + 10.0 * k, tile.y + 10.0 * k, 36.0 * k, 36.0 * k), &format!("public/icons/files/{}.svg", look.icon));
    if !ext.is_empty() {
        let pill = sink.text_width(ext, 10.0 * k) + 10.0 * k;
        sink.round(Rect::new(tile.x + tile.w + 6.0 * k - pill, tile.y + tile.h + (HANG - PILL_H) * k, pill, PILL_H * k), PILL_H / 2.0 * k, PILL);
        sink.text(tile.x + tile.w + 11.0 * k - pill, tile.y + tile.h + (HANG - PILL_H / 2.0) * k, ext, 10.0 * k, WHITE);
    }
    let x = tile.x + (TILE + GAP) * k;
    let names = fold(sink, &doc.name, 15.0 * k, at.x + at.w - gutter.unwrap_or(0.0).max(ICON * k) - GAP * k - x);
    let (step, count) = (18.0 * k, names.len() as f32);
    let top = mid - (count + 1.0) * step / 2.0;
    for (i, name) in names.iter().enumerate() {
        sink.text(x, top + (i as f32 + 0.5) * step, name, 15.0 * k, ink);
    }
    let y = top + (count + 0.5) * step;
    let size = human(doc.size);
    sink.text(x, y, &size, 12.0 * k, quiet);
    if doc.path.is_empty() {
        let (cx, cy) = match gutter {
            Some(wide) => (at.x + at.w - wide.max(ICON * k) / 2.0, at.y + (TILE - SMALL) / 2.0 * k),
            None => (at.x + at.w - ICON * k / 2.0, mid),
        };
        sink.image(Rect::new(cx - ICON * k / 2.0, cy - ICON * k / 2.0, ICON * k, ICON * k), "public/icons/download.svg");
    }
}

pub fn attachment(i: usize, list: &List<VecSource, Style>, jid: &str) {
    let Some(record) = list.source.id_at(i) else { return };
    match (list.style.documents.get(&record), list.style.keys.get(&record)) {
        (Some(doc), _) if !doc.path.is_empty() => utils::launch(doc.path.clone()),
        (Some(_), Some(id)) => event::download(jid, id),
        _ => {}
    }
}
