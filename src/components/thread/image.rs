use blenderui::prelude::Signal;
use blenderui::vlist::{ItemSource, List, VecSource};

use super::sticker;
use super::style::{now_ms, Style};
use crate::backend::event;
use crate::backend::kind::Kind;
use crate::backend::media::Media;
use crate::storage::media::{full, kept, plain, thumb};
use crate::utils;

const WIDE: f32 = 280.0;
const TALL: f32 = 340.0;
pub const INSET: f32 = 6.0;
pub const UNDER: f32 = 6.0;

pub struct Picture {
    pub id: String,
    pub tag: String,
    pub w: f32,
    pub h: f32,
    pub loading: bool,
    pub done: u32,
    pub loose: bool,
    pub video: bool,
    pub gif: bool,
    file: String,
    preview: String,
    poster: String,
}

impl Picture {
    pub const fn full(&self) -> bool {
        !self.file.is_empty()
    }

    pub fn path(&self) -> &str {
        &self.file
    }

    pub fn shown(&self) -> &str {
        match (self.full(), self.video) {
            (true, true) => &self.poster,
            (true, false) => &self.file,
            _ => &self.preview,
        }
    }
}

pub fn picture(media: Option<&Media>, id: &str, kind: Kind) -> Option<Picture> {
    let media = media.filter(|m| kind.pictured() && !m.hash.is_empty())?;
    let (video, loose) = (kind.clip(), kind == Kind::Sticker);
    let wide = if loose { sticker::SIZE } else { WIDE };
    let h = if media.w * media.h == 0 { wide } else { (wide * media.h as f32 / media.w as f32).min(TALL) };
    let file = if video { kept(&media.hash, &media.name) } else { full(&media.hash) }.unwrap_or_default();
    let still = |sharp: bool| media.cached.then(|| if sharp { plain(&media.hash) } else { thumb(&media.hash) }).flatten().unwrap_or_default();
    let (preview, poster) = (if file.is_empty() { still(loose) } else { String::new() }, if video { still(true) } else { String::new() });
    let tag = if media.size == 0 { String::new() } else { utils::size(media.size) };
    Some(Picture { id: id.into(), tag, w: wide, h, loading: false, done: 0, loose, video, gif: kind == Kind::Gif, file, preview, poster })
}

pub fn download(i: usize, list: &mut List<VecSource, Style>, jid: &str) {
    let record = list.source.id_at(i);
    if let Some(p) = record.and_then(|r| list.style.pictures.get_mut(&r)).filter(|p| !p.full() && !p.loading) {
        p.loading = true;
        event::download(jid, &p.id);
    }
}

pub fn zoom(i: usize, list: &List<VecSource, Style>, view: Signal<Option<String>>) {
    if let Some(p) = list.source.id_at(i).and_then(|r| list.style.pictures.get(&r)).filter(|p| p.full()) {
        view.set(Some(p.file.as_str().into()));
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
        p.file = path;
        if !p.loose {
            let _ = std::fs::remove_file(std::mem::take(&mut p.preview));
        }
    }
}
