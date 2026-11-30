use blenderui::vlist::{List, VecSource};

use super::format::link;
use super::style::Style;

pub fn visit(i: usize, nth: u32, list: &List<VecSource, Style>) {
    if let Some(url) = list.source.get(i).and_then(|m| link(&m.text, nth as usize)) {
        let _ = open::that_detached(if url.starts_with("www.") { format!("https://{url}") } else { url.into() });
    }
}
