pub mod avatars;
pub mod db;
pub mod media;
pub mod messages;
pub mod pending;

use std::path::PathBuf;

#[cfg(test)]
pub static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn root() -> PathBuf {
    let home = if cfg!(test) { Some(std::env::temp_dir().join(format!("whatzapp-test-{}", std::process::id()))) } else { std::env::var_os("WHATZAPP_HOME").map(PathBuf::from) };
    let local = || std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("WhatZapp"));
    let root = home.or_else(local).unwrap_or_else(|| PathBuf::from("."));
    let _ = std::fs::create_dir_all(&root);
    root
}

pub fn dir(name: &str) -> PathBuf {
    let dir = root().join(name);
    let _ = std::fs::create_dir_all(&dir);
    dir
}
