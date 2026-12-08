use sha2::Digest;

use crate::theme;

/// join classes
#[must_use]
pub fn cx(parts: &[&str]) -> String {
    parts.iter().copied().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ")
}

/// theme colors inlinning
#[must_use]
pub fn style(props: &[(&str, &str)]) -> String {
    props
        .iter()
        .map(|(prop, name)| format!("{prop}:{}", theme::color(name)))
        .collect::<Vec<_>>()
        .join(";")
}

#[must_use]
pub fn is_group(jid: &str) -> bool {
    jid.ends_with("@g.us")
}

/// initial or ?
#[must_use]
pub fn initial(name: &str) -> String {
    name.chars().find(|c| c.is_alphanumeric()).or_else(|| name.chars().next()).map_or_else(|| '?'.to_string(), |c| c.to_uppercase().to_string())
}

/// the number or name before the server and device
#[must_use]
pub fn user(jid: &str) -> &str {
    jid.split(['@', ':']).next().unwrap_or_default()
}

const SHORTEST: usize = 6;

/// digits of every @number tag
#[must_use]
pub fn tags(text: &str) -> Vec<std::ops::Range<usize>> {
    let digits = |at: usize| text[at + 1..].bytes().take_while(u8::is_ascii_digit).count();
    text.match_indices('@').map(|(at, _)| at + 1..at + 1 + digits(at)).filter(|r| r.len() >= SHORTEST).collect()
}

/// text with the digits of its n-th tag swapped for the n-th number
#[must_use]
pub fn retag(text: &str, numbers: impl IntoIterator<Item = String>) -> String {
    let (mut out, mut at) = (String::with_capacity(text.len()), 0);
    for (r, number) in tags(text).into_iter().zip(numbers) {
        out.push_str(&text[at..r.start]);
        out.push_str(&number);
        at = r.end;
    }
    out.push_str(&text[at..]);
    out
}

pub fn locate(path: &str) {
    let path = path.to_owned();
    std::thread::spawn(move || {
        let shown = if cfg!(windows) {
            std::process::Command::new("explorer").arg(format!("/select,{path}")).spawn().is_ok()
        } else if cfg!(target_os = "macos") {
            std::process::Command::new("open").args(["-R", &path]).spawn().is_ok()
        } else {
            false
        };
        if let (false, Some(folder)) = (shown, std::path::Path::new(&path).parent()) {
            let _ = open::that(folder);
        }
    });
}

pub fn launch(target: String) {
    std::thread::spawn(move || open::that(target));
}

#[must_use]
pub fn size(bytes: u64) -> String {
    match bytes {
        b if b >= 1 << 30 => format!("{:.1} GB", b as f64 / f64::from(1 << 30)),
        b if b >= 1 << 20 => format!("{:.1} MB", b as f64 / f64::from(1 << 20)),
        b => format!("{} KB", b.div_ceil(1 << 10)),
    }
}

#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

#[must_use]
pub fn unhex(text: &str) -> Vec<u8> {
    (0..text.len() / 2).filter_map(|at| u8::from_str_radix(text.get(2 * at..2 * at + 2)?, 16).ok()).collect()
}

#[must_use]
pub fn file_name(path: &str) -> String {
    std::path::Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or("file").to_string()
}

#[must_use]
pub fn extension(name: &str) -> String {
    std::path::Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or_default().to_uppercase()
}

#[must_use]
pub fn is_video(path: &str) -> bool {
    std::path::Path::new(path).extension().and_then(|e| e.to_str()).is_some_and(|e| ["mp4", "mov", "mkv", "webm", "m4v", "avi", "3gp"].iter().any(|v| e.eq_ignore_ascii_case(v)))
}

#[must_use]
pub fn visual(mime: &str) -> bool {
    mime.starts_with("image/") || mime.starts_with("video/")
}

#[must_use]
pub fn mime(name: &str) -> String {
    mime_guess::from_path(name).first_or_octet_stream().to_string()
}

#[must_use]
pub fn fetch(source: &str, limit: u64, hash: &str) -> Option<Vec<u8>> {
    let mut response = ureq::get(source).call().ok()?;
    let bytes = response.body_mut().with_config().limit(limit).read_to_vec().ok()?;
    (hex(&sha2::Sha256::digest(&bytes)) == hash).then_some(bytes)
}
