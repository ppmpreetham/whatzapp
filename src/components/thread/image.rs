use blenderui::prelude::Signal;
use blenderui::vlist::{ItemSource, List, VecSource};

use super::sticker;
use super::style::{now_ms, Style};
use crate::backend::event;
use crate::backend::kind::Kind;
use crate::backend::media::Media;
use crate::storage::media::{full, plain, thumb};

const WIDE: f32 = 280.0;
const TALL: f32 = 340.0;
pub const INSET: f32 = 6.0;
pub const UNDER: f32 = 6.0;

pub struct Picture {
    pub id: String,
    pub path: String,
    pub w: f32,
    pub h: f32,
    pub full: bool,
    pub loading: bool,
    pub done: u32,
    pub size: u64,
    pub loose: bool,
}

pub fn picture(media: Option<&Media>, id: &str, kind: Kind) -> Option<Picture> {
    let media = media.filter(|m| kind.pictured() && !m.hash.is_empty())?;
    let loose = kind == Kind::Sticker;
    let wide = if loose { sticker::SIZE } else { WIDE };
    let h = if media.w * media.h == 0 { wide } else { (wide * media.h as f32 / media.w as f32).min(TALL) };
    let sharp = full(&media.hash);
    let preview = if loose { plain(&media.hash) } else { thumb(&media.hash) };
    let path = sharp.clone().or_else(|| preview.filter(|_| media.cached)).unwrap_or_default();
    Some(Picture { id: id.into(), path, w: wide, h, full: sharp.is_some(), loading: false, done: 0, size: media.size, loose })
}

pub fn download(i: usize, list: &mut List<VecSource, Style>, jid: &str) {
    let record = list.source.id_at(i);
    if let Some(p) = record.and_then(|r| list.style.pictures.get_mut(&r)).filter(|p| !p.full && !p.loading) {
        p.loading = true;
        event::download(jid, &p.id);
    }
}

pub fn zoom(i: usize, list: &List<VecSource, Style>, view: Signal<Option<String>>) {
    if let Some(p) = list.source.id_at(i).and_then(|r| list.style.pictures.get(&r)).filter(|p| p.full) {
        view.set(Some(p.path.as_str().into()));
    }
}

pub fn arrived(list: &mut List<VecSource, Style>, record: u64, path: String) {
    if let Some(doc) = list.style.documents.get_mut(&record) {
        doc.arrived(path);
        return;
    }
    if let Some(clip) = list.style.audios.get_mut(&record) {
        clip.arrived(path);
        return;
    }
    if let Some(p) = list.style.pictures.get_mut(&record) {
        p.loading = false;
        p.done = now_ms();
        p.full = !path.is_empty();
        if p.full {
            p.path = path;
        }
    }
}
