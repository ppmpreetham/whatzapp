use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use serde::Deserialize;

use crate::backend::event::{self, Event};
use crate::components::thread::restyle;
use crate::fonts::Phase;
use crate::hub::Hub;
use crate::{storage, utils};

const LIMIT: u64 = 16 * 1024 * 1024;
const CHOICE: &str = "pack";
const BUILT_IN: &str = "public/icons/files";
const CATPPUCCIN: &str = "https://github.com/catppuccin/vscode-icons/releases/download/v1.26.0/catppuccin-vsc-icons-1.26.0.vsix";
const CATPPUCCIN_HASH: &str = "57566136d0a8ba8d040eb6e5be866c88ccbb04f3d219d3a7e52a19978900ff3d";

pub struct Pack {
    pub name: &'static str,
    pub id: &'static str,
    pub note: &'static str,
    source: &'static str,
    hash: &'static str,
    base: &'static str,
    theme: &'static str,
}

const MATERIAL: &str = "https://open-vsx.org/api/PKief/material-icon-theme/5.40.0/file/PKief.material-icon-theme-5.40.0.vsix";
const MATERIAL_HASH: &str = "55b565f200881abfd807baf9be52fce45fd52fef013ba71b0f8394984ce1ae06";

const MAINTAINED: &str = "https://open-vsx.org/api/yusifaliyevpro/vscicons/1.3.0/file/yusifaliyevpro.vscicons-1.3.0.vsix";
const MAINTAINED_HASH: &str = "f251d090855f0ac9fea541f015a4bf775f1156df2c56307f7cfb925560463b49";
const VSCODE: &str = "https://open-vsx.org/api/vscode-icons-team/vscode-icons/13.0.0/file/vscode-icons-team.vscode-icons-13.0.0.vsix";
const VSCODE_HASH: &str = "89aa767f87f09dc966efe2e70bed20321d5cb5b2f43fd413598fb6913a9f99c5";
const GREAT: &str = "https://open-vsx.org/api/emmanuelbeziat/vscode-great-icons/2.1.121/file/emmanuelbeziat.vscode-great-icons-2.1.121.vsix";
const GREAT_HASH: &str = "ecb4094dd010a60db5556eedb6fd8420420d1a9915dec1eb533bcd567fc656dd";
const SIMPLE: &str = "https://open-vsx.org/api/LaurentTreguier/vscode-simple-icons/1.16.0/file/LaurentTreguier.vscode-simple-icons-1.16.0.vsix";
const SIMPLE_HASH: &str = "80eb934c5e75d240a7de459964f6e76b5bde5a7021582d8b90f8befddb180d35";

pub const PACKS: [Pack; 11] = [
    Pack { name: "Built-in", id: "", note: "Included", source: "", hash: "", base: "", theme: "theme.json" },
    Pack { name: "Material Icon Theme", id: "material", note: "0.9 MB download", source: MATERIAL, hash: MATERIAL_HASH, base: "extension", theme: "dist/material-icons.json" },
    Pack { name: "Icons Maintained", id: "maintained", note: "1.0 MB download", source: MAINTAINED, hash: MAINTAINED_HASH, base: "extension", theme: "icons.json" },
    Pack { name: "VSCode Icons", id: "vscode", note: "2.5 MB download", source: VSCODE, hash: VSCODE_HASH, base: "extension", theme: "dist/src/vsicons-icon-theme.json" },
    Pack { name: "VSCode Great Icons", id: "great", note: "0.8 MB download", source: GREAT, hash: GREAT_HASH, base: "extension", theme: "icons.json" },
    Pack { name: "Simple Icons", id: "simple", note: "0.4 MB download", source: SIMPLE, hash: SIMPLE_HASH, base: "extension", theme: "simple-icons.json" },
    Pack { name: "Simple Icons Minimal", id: "minimal", note: "0.4 MB download", source: SIMPLE, hash: SIMPLE_HASH, base: "extension", theme: "minimalistic-icons.json" },
    Pack { name: "Catppuccin Mocha", id: "mocha", note: "1.9 MB download", source: CATPPUCCIN, hash: CATPPUCCIN_HASH, base: "extension/dist/mocha", theme: "theme.json" },
    Pack { name: "Catppuccin Macchiato", id: "macchiato", note: "1.9 MB download", source: CATPPUCCIN, hash: CATPPUCCIN_HASH, base: "extension/dist/macchiato", theme: "theme.json" },
    Pack { name: "Catppuccin Frapp\u{00E9}", id: "frappe", note: "1.9 MB download", source: CATPPUCCIN, hash: CATPPUCCIN_HASH, base: "extension/dist/frappe", theme: "theme.json" },
    Pack { name: "Catppuccin Latte", id: "latte", note: "1.9 MB download", source: CATPPUCCIN, hash: CATPPUCCIN_HASH, base: "extension/dist/latte", theme: "theme.json" },
];

#[derive(Deserialize, Default)]
struct Icon {
    #[serde(default, rename = "iconPath")]
    path: String,
}

#[derive(Deserialize, Default)]
struct Theme {
    #[serde(default)]
    file: String,
    #[serde(default, rename = "fileExtensions")]
    extensions: HashMap<String, String>,
    #[serde(default, rename = "fileNames")]
    names: HashMap<String, String>,
    #[serde(rename = "iconDefinitions")]
    icons: HashMap<String, Icon>,
}

#[derive(Default)]
struct Active {
    root: PathBuf,
    theme: Theme,
}

static ACTIVE: Mutex<Option<Active>> = Mutex::new(None);

impl Active {
    fn icon(&self, name: &str) -> String {
        let (name, theme) = (name.to_lowercase(), &self.theme);
        let id = theme.names.get(&name).or_else(|| name.match_indices('.').find_map(|(at, _)| theme.extensions.get(&name[at + 1..]))).unwrap_or(&theme.file);
        theme.icons.get(id).filter(|icon| !icon.path.is_empty()).map_or_else(String::new, |icon| self.root.join(icon.path.trim_start_matches("./")).to_string_lossy().into_owned())
    }
}

fn folder(id: &str) -> PathBuf {
    if id.is_empty() { PathBuf::from(BUILT_IN) } else { storage::dir("icons").join(id) }
}

fn load(id: &str) -> Option<Active> {
    let json = folder(id).join(PACKS.iter().find(|p| p.id == id)?.theme);
    let theme = serde_json::from_slice(&std::fs::read(&json).ok()?).ok()?;
    Some(Active { root: json.parent()?.to_path_buf(), theme })
}

pub fn chosen() -> String {
    std::fs::read_to_string(storage::root().join(CHOICE)).map(|id| id.trim().to_string()).unwrap_or_default()
}

pub fn path(name: &str) -> String {
    let mut slot = ACTIVE.lock().unwrap_or_else(PoisonError::into_inner);
    slot.get_or_insert_with(|| load(&chosen()).or_else(|| load("")).unwrap_or_default()).icon(name)
}

pub fn phases() -> HashMap<String, Phase> {
    PACKS.iter().map(|p| (p.id.into(), if folder(p.id).join(p.theme).exists() { Phase::Done } else { Phase::Ready })).collect()
}

fn select(hub: Hub, cx: &mut blenderui::App, at: usize) {
    let id = PACKS[at].id;
    let _ = std::fs::write(storage::root().join(CHOICE), id);
    *ACTIVE.lock().unwrap_or_else(PoisonError::into_inner) = load(id);
    hub.pack.set(id.into());
    hub.inbox.update(|c| restyle(c, cx));
}

pub fn act(hub: Hub, cx: &mut blenderui::App, at: usize) {
    let pack = &PACKS[at];
    if hub.icons.with(|m| m.get(pack.id) == Some(&Phase::Done)) {
        select(hub, cx, at);
    } else {
        hub.icons.update(|m| {
            m.insert(pack.id.into(), Phase::Loading);
        });
        std::thread::spawn(move || event::emit(Event::Pack { id: pack.id.into(), ok: download(pack).is_some() }));
    }
}

pub fn finish(hub: Hub, cx: &mut blenderui::App, id: &str, ok: bool) {
    hub.icons.update(|m| {
        m.insert(id.into(), if ok { Phase::Done } else { Phase::Failed });
    });
    if let (true, Some(at)) = (ok, PACKS.iter().position(|p| p.id == id)) {
        select(hub, cx, at);
    }
}

fn download(pack: &Pack) -> Option<()> {
    let bytes = utils::fetch(pack.source, LIMIT, pack.hash)?;
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).ok()?;
    let (part, root) = (folder(&format!("{}.part", pack.id)), folder(pack.id));
    let _ = std::fs::remove_dir_all(&part);
    for at in 0..zip.len() {
        let mut entry = zip.by_index(at).ok()?;
        let Ok(name) = entry.name().map(std::borrow::Cow::into_owned) else { continue };
        let Some(inner) = name.strip_prefix(pack.base).map(|rest| rest.trim_start_matches('/').to_owned()) else { continue };
        let svg = std::path::Path::new(&inner).extension().is_some_and(|e| e.eq_ignore_ascii_case("svg"));
        if inner.contains("..") || !(inner == pack.theme || svg) {
            continue;
        }
        let target = part.join(&inner);
        std::fs::create_dir_all(target.parent()?).ok()?;
        let mut data = Vec::new();
        entry.read_to_end(&mut data).ok()?;
        std::fs::write(target, data).ok()?;
    }
    let _ = std::fs::remove_dir_all(&root);
    std::fs::rename(part, root).ok()
}
