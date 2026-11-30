use blenderui::vlist::{ItemSource, List, VecSource};

use super::format::link;
use super::style::Style;

pub fn visit(i: usize, nth: u32, list: &List<VecSource, Style>) {
    let url = list.source.id_at(i).and_then(|id| list.style.marks.get(&id)).zip(list.source.get(i)).and_then(|(marks, m)| link(&m.text, marks, nth as usize));
    if let Some(url) = url {
        let target: String = if url.starts_with("www.") { format!("https://{url}") } else { url.into() };
        std::thread::spawn(move || open::that(target));
    }
}
