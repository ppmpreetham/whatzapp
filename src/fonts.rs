use std::collections::HashMap;

use sha2::{Digest, Sha256};

use crate::backend::event::{self, Event};
use crate::hub::Hub;
use crate::storage;

const LIMIT: u64 = 32 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Loading,
    Done,
    Failed,
}

pub struct Font {
    pub language: &'static str,
    pub file: &'static str,
    source: &'static str,
    pub megabytes: f32,
    hash: &'static str,
}

pub const FONTS: [Font; 12] = [
    Font { language: "Arabic", file: "NotoSansArabic-Regular.ttf", source: "https://github.com/notofonts/notofonts.github.io/raw/main/fonts/NotoSansArabic/hinted/ttf/NotoSansArabic-Regular.ttf", megabytes: 0.2, hash: "bdff3e5659d67e67def05b33f749683b9376ae819d65d3dd62ac4640b3aaef48" },
    Font { language: "Hebrew", file: "NotoSansHebrew-Regular.ttf", source: "https://github.com/notofonts/notofonts.github.io/raw/main/fonts/NotoSansHebrew/hinted/ttf/NotoSansHebrew-Regular.ttf", megabytes: 0.03, hash: "cdefaf8efd47045f6820928eba84db5bed7557539328952b5f828315485e02ee" },
    Font { language: "Hindi", file: "NotoSansDevanagari-Regular.ttf", source: "https://github.com/notofonts/notofonts.github.io/raw/main/fonts/NotoSansDevanagari/hinted/ttf/NotoSansDevanagari-Regular.ttf", megabytes: 0.2, hash: "4e3c66638958c3e2ab5d37f47a8deb89fffeb7be9985c665a519bbc7ba762313" },
    Font { language: "Bengali", file: "NotoSansBengali-Regular.ttf", source: "https://github.com/notofonts/notofonts.github.io/raw/main/fonts/NotoSansBengali/hinted/ttf/NotoSansBengali-Regular.ttf", megabytes: 0.1, hash: "b55c62ee531e3214da6c0701daecea89a52ba42db7d8206b92e6b51f397a3193" },
    Font { language: "Punjabi", file: "NotoSansGurmukhi-Regular.ttf", source: "https://github.com/notofonts/notofonts.github.io/raw/main/fonts/NotoSansGurmukhi/hinted/ttf/NotoSansGurmukhi-Regular.ttf", megabytes: 0.1, hash: "658d0207da305a1411c539a8b0bbeda64d4146e54fb4827facddb890b6b90d74" },
    Font { language: "Gujarati", file: "NotoSansGujarati-Regular.ttf", source: "https://github.com/notofonts/notofonts.github.io/raw/main/fonts/NotoSansGujarati/hinted/ttf/NotoSansGujarati-Regular.ttf", megabytes: 0.2, hash: "9b5a7aaeeb649a2e75a49d8b006a1f87db1b61c0df3b001609f4e0725d88dbf6" },
    Font { language: "Tamil", file: "NotoSansTamil-Regular.ttf", source: "https://github.com/notofonts/notofonts.github.io/raw/main/fonts/NotoSansTamil/hinted/ttf/NotoSansTamil-Regular.ttf", megabytes: 0.1, hash: "3c0a186feb3c63c7f6d63e1511dcdc144e745ae09b98e217c83f3e317974f6f9" },
    Font { language: "Telugu", file: "NotoSansTelugu-Regular.ttf", source: "https://github.com/notofonts/notofonts.github.io/raw/main/fonts/NotoSansTelugu/hinted/ttf/NotoSansTelugu-Regular.ttf", megabytes: 0.2, hash: "b274780b69d1d23fe84b55e809a152cb2ac5306d33864b1f87622f6971871aae" },
    Font { language: "Thai", file: "NotoSansThai-Regular.ttf", source: "https://github.com/notofonts/notofonts.github.io/raw/main/fonts/NotoSansThai/hinted/ttf/NotoSansThai-Regular.ttf", megabytes: 0.04, hash: "61cf814eec46b294d6ea4401ac295d0cecd5207bd2331dcc5a15e7301d30ee44" },
    Font { language: "Chinese", file: "NotoSansSC-Regular.otf", source: "https://github.com/notofonts/noto-cjk/raw/main/Sans/SubsetOTF/SC/NotoSansSC-Regular.otf", megabytes: 8.3, hash: "faa6c9df652116dde789d351359f3d7e5d2285a2b2a1f04a2d7244df706d5ea9" },
    Font { language: "Japanese", file: "NotoSansJP-Regular.otf", source: "https://github.com/notofonts/noto-cjk/raw/main/Sans/SubsetOTF/JP/NotoSansJP-Regular.otf", megabytes: 4.5, hash: "dff723ba59d57d136764a04b9b2d03205544f7cd785a711442d6d2d085ac5073" },
    Font { language: "Korean", file: "NotoSansKR-Regular.otf", source: "https://github.com/notofonts/noto-cjk/raw/main/Sans/SubsetOTF/KR/NotoSansKR-Regular.otf", megabytes: 4.6, hash: "69975a0ac8472717870aefeab0a4d52739308d90856b9955313b2ad5e0148d68" },
];

pub fn folder() -> std::path::PathBuf {
    storage::dir("fonts")
}

pub fn phases() -> HashMap<String, Phase> {
    let folder = folder();
    FONTS.iter().map(|f| (f.file.into(), if folder.join(f.file).exists() { Phase::Done } else { Phase::Ready })).collect()
}

pub fn start(hub: Hub, at: usize) {
    let font = &FONTS[at];
    hub.fonts.update(|m| {
        m.insert(font.file.into(), Phase::Loading);
    });
    std::thread::spawn(move || event::emit(Event::Font { file: font.file.into(), ok: download(font).is_some() }));
}

pub fn finish(hub: Hub, file: &str, ok: bool) {
    hub.fonts.update(|m| {
        m.insert(file.into(), if ok { Phase::Done } else { Phase::Failed });
    });
    if ok {
        blenderui::refresh_fonts();
    }
}

fn download(font: &Font) -> Option<()> {
    let mut response = ureq::get(font.source).call().ok()?;
    let bytes = response.body_mut().with_config().limit(LIMIT).read_to_vec().ok()?;
    let digest: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    (digest == font.hash).then_some(())?;
    let target = folder().join(font.file);
    let part = target.with_extension("part");
    std::fs::write(&part, bytes).ok()?;
    std::fs::rename(part, target).ok()
}
