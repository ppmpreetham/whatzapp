use std::fs::{self, File};
use std::io::{self, Cursor};
use std::path::PathBuf;

use crate::backend::event::{emit, Event};
use crate::utils;

const LATEST: &str = "https://api.github.com/repos/ppmpreetham/whatzapp/releases/latest";
const LIMIT: u64 = 256 * 1024 * 1024;
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Default, PartialEq, Eq)]
pub enum Stage {
    #[default]
    Idle,
    Checking,
    Current,
    Found(Release),
    Loading,
    Ready,
    Failed,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Release {
    tag: String,
    url: String,
    hash: String,
    page: String,
}

impl Stage {
    #[must_use]
    pub fn line(&self) -> (String, &'static str, bool) {
        match self {
            Self::Idle => (format!("Version {VERSION}"), "Check", true),
            Self::Checking => ("Checking for updates".into(), "Checking", false),
            Self::Current => (format!("Version {VERSION} is the latest"), "Check", true),
            Self::Found(release) => (format!("{} is available", release.tag), if cfg!(windows) { "Update" } else { "Download" }, true),
            Self::Loading => ("Downloading the update".into(), "Updating", false),
            Self::Ready => ("Restart to finish updating".into(), "Restart", true),
            Self::Failed => ("Could not update".into(), "Retry", true),
        }
    }
}

fn parts(version: &str) -> Vec<u32> {
    version.trim_start_matches('v').split('.').filter_map(|n| n.parse().ok()).collect()
}

fn look() -> Option<Stage> {
    let mut response = ureq::get(LATEST).header("Accept", "application/vnd.github+json").call().ok()?;
    let json: serde_json::Value = serde_json::from_str(&response.body_mut().read_to_string().ok()?).ok()?;
    let tag = json["tag_name"].as_str()?;
    if parts(tag) <= parts(VERSION) {
        return Some(Stage::Current);
    }
    let suffix = if cfg!(windows) { "windows.zip" } else { "linux.tar.gz" };
    let asset = json["assets"].as_array()?.iter().find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(suffix)))?;
    let text = |value: &serde_json::Value| value.as_str().unwrap_or_default().to_owned();
    Some(Stage::Found(Release { tag: tag.into(), url: text(&asset["browser_download_url"]), hash: text(&asset["digest"]).trim_start_matches("sha256:").into(), page: text(&json["html_url"]) }))
}

pub fn check() {
    std::thread::spawn(|| {
        if let Ok(exe) = std::env::current_exe() {
            let _ = fs::remove_file(exe.with_extension("old"));
        }
        emit(Event::Update(look().unwrap_or(Stage::Failed)));
    });
}

pub fn install(release: Release) {
    if cfg!(windows) {
        emit(Event::Update(Stage::Loading));
        std::thread::spawn(move || emit(Event::Update(if apply(&release).is_some() { Stage::Ready } else { Stage::Failed })));
    } else {
        utils::launch(release.page);
    }
}

fn apply(release: &Release) -> Option<()> {
    let mut zip = zip::ZipArchive::new(Cursor::new(utils::fetch(&release.url, LIMIT, &release.hash)?)).ok()?;
    let exe = std::env::current_exe().ok()?;
    let home = exe.parent()?;
    for at in 0..zip.len() {
        let mut file = zip.by_index(at).ok()?;
        let inner: PathBuf = file.enclosed_name()?.components().skip(1).collect();
        if inner.as_os_str().is_empty() {
            continue;
        }
        let target = home.join(&inner);
        if file.is_dir() {
            fs::create_dir_all(&target).ok()?;
            continue;
        }
        fs::create_dir_all(target.parent()?).ok()?;
        if Some(inner.as_os_str()) == exe.file_name() {
            fs::rename(&exe, exe.with_extension("old")).ok()?;
        }
        io::copy(&mut file, &mut File::create(&target).ok()?).ok()?;
    }
    Some(())
}

pub fn restart() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).spawn();
    }
    std::process::exit(0);
}
