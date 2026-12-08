use std::collections::BTreeMap;
use std::ops::Range;

use blenderui::prelude::*;

use super::picker::supported;
use crate::components::thread::{name, swatch, Chats};
use crate::backend::model::EVERYONE;
use crate::utils;

const REACH: usize = 32;
const MOST: usize = 8;
const ROW: f32 = 36.0;

pub type People = BTreeMap<String, String>;

#[derive(Clone)]
pub struct Mark {
    pub at: (f32, f32),
    pub size: (f32, f32),
    pub settled: bool,
}

#[derive(Clone, Default)]
pub struct Marks {
    pub text: String,
    pub items: Vec<Mark>,
}

struct Entry {
    glyph: Option<&'static str>,
    name: String,
    hint: String,
    insert: String,
}

pub fn crowd<R>(inbox: Signal<Chats>, chat: usize, f: impl FnOnce(&People) -> R) -> R {
    let who: People = inbox.with(|c| match c.list.get(chat).filter(|c| utils::is_group(&c.jid)) {
        Some(c) => c.people.keys().map(|jid| (jid.clone(), if jid == EVERYONE { EVERYONE.into() } else { name(jid) })).collect(),
        None => People::new(),
    });
    f(&who)
}

fn trigger(text: &str, mark: char, shortest: usize) -> Option<(usize, &str)> {
    let mut from = text.len().saturating_sub(REACH);
    while !text.is_char_boundary(from) {
        from += 1;
    }
    let at = from + text[from..].rfind(mark)?;
    let word = &text[at + mark.len_utf8()..];
    let fresh = text[..at].chars().next_back().is_none_or(char::is_whitespace);
    (fresh && word.len() >= shortest && word.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '+' | '-'))).then_some((at, word))
}

fn emoji(word: &str) -> Vec<Entry> {
    let word = word.to_lowercase();
    let mut found: Vec<_> = emojis::iter().filter(|e| supported(e)).filter_map(|e| Some((e, e.shortcodes().find(|s| s.starts_with(&word))?))).collect();
    found.sort_by_key(|(_, code)| code.len());
    found.truncate(MOST);
    found.into_iter().map(|(e, code)| Entry { glyph: Some(e.as_str()), name: format!(":{code}:"), hint: String::new(), insert: e.as_str().into() }).collect()
}

fn people(word: &str, who: &People) -> Vec<Entry> {
    let word = word.to_lowercase();
    let mut found: Vec<_> = who.iter().filter(|(_, name)| name.to_lowercase().contains(&word)).collect();
    found.sort_by_key(|(_, name)| (!name.to_lowercase().starts_with(&word), name.len()));
    found.truncate(MOST);
    found.into_iter().map(|(jid, name)| Entry { glyph: None, name: name.clone(), hint: if name == utils::user(jid) { String::new() } else { format!("@{}", utils::user(jid)) }, insert: format!("@{name}  ") }).collect()
}

fn suggest(text: &str, who: &People) -> Option<(usize, Vec<Entry>)> {
    let (at, entries) = match (trigger(text, ':', 1), trigger(text, '@', 0)) {
        (Some((at, word)), _) => (at, emoji(word)),
        (_, Some((at, word))) => (at, people(word, who)),
        _ => return None,
    };
    Some((at, entries)).filter(|(_, found)| !found.is_empty())
}

fn named<'a>(text: &str, who: &'a People) -> Vec<(Range<usize>, &'a str)> {
    if !text.contains('@') {
        return Vec::new();
    }
    let mut found: Vec<_> = who.iter().flat_map(|(jid, name)| text.match_indices(&format!("@{name}")).map(|(at, tag)| (at..at + tag.len(), jid.as_str())).collect::<Vec<_>>()).collect();
    found.sort_by_key(|(r, _)| (r.start, std::cmp::Reverse(r.end)));
    found.dedup_by(|current, previous| current.0.start < previous.0.end);
    found
}

pub fn marks(text: &str, who: &People) -> Vec<(Range<usize>, bool)> {
    let named = named(text, who);
    let mut found: Vec<_> = named.iter().map(|(r, _)| (r.clone(), true)).collect();
    found.extend(trigger(text, '@', 0).filter(|(at, word)| named.iter().all(|(r, _)| r.end <= *at || r.start >= at + 1 + word.len())).map(|(at, word)| (at..at + 1 + word.len(), false)));
    found
}

pub fn tagged(text: &str, who: &People) -> (String, Vec<String>) {
    let (mut out, mut at, mut jids) = (String::with_capacity(text.len()), 0, Vec::new());
    for (range, jid) in named(text, who) {
        out.push_str(&text[at..range.start]);
        out.push('@');
        out.push_str(utils::user(jid));
        if !jids.iter().any(|seen| seen == jid) {
            jids.push(jid.to_string());
        }
        at = range.end + usize::from(text[range.end..].starts_with("  "));
    }
    out.push_str(&text[at..]);
    (out, jids)
}

pub fn dress(w: &mut blenderui::Window, text: &str, who: &People) -> Marks {
    let Some((ox, oy)) = w.bounds_of("composer").map(|b| (b.origin.x, b.origin.y)) else { return Marks::default() };
    let items = marks(text, who)
        .into_iter()
        .filter_map(|(r, settled)| {
            let ((x, y, h), (end, ey, _)) = (w.text_position("composer", r.start)?, w.text_position("composer", r.end)?);
            ((y - ey).abs() < 1.0).then_some(Mark { at: (x - ox, y - oy), size: (end - x, h), settled })
        })
        .collect();
    Marks { text: text.into(), items }
}

pub fn hop(w: &mut blenderui::Window, draft: Signal<String>, who: &People, key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    if !["left", "right", "backspace", "delete"].iter().any(|k| key.ends_with(k)) {
        return false;
    }
    let Some(caret) = w.caret("composer") else { return false };
    let text = draft.get();
    let found = named(&text, who).into_iter().map(|(r, _)| r).find(|r| if key.ends_with("left") || key.ends_with("backspace") { r.start < caret && caret <= r.end } else { r.start <= caret && caret < r.end });
    let Some(range) = found else { return false };
    match key.as_str() {
        k if k.ends_with("left") => w.set_caret("composer", range.start),
        k if k.ends_with("right") => w.set_caret("composer", range.end),
        k if k.ends_with("backspace") || k.ends_with("delete") => {
            w.replace_text("composer", range.start, range.end, "");
            draft.update(|d| d.replace_range(range, ""));
        }
        _ => return false,
    }
    true
}

pub fn open(text: &str, who: &People) -> bool {
    suggest(text, who).is_some()
}

pub fn commit(w: &mut blenderui::Window, draft: Signal<String>, list: Shortcode, nth: usize, who: &People, end: usize) -> bool {
    let Some((start, insert)) = draft.with(|d| suggest(d, who).and_then(|(at, found)| found.into_iter().nth(nth).map(|entry| (at, entry.insert)))) else { return false };
    w.replace_text("composer", start, end, &insert);
    draft.update(|d| d.replace_range(start.., &insert));
    list.marks.set(draft.with(|d| dress(w, d, who)));
    true
}

#[derive(Clone, Copy)]
pub struct Shortcode {
    count: Signal<usize>,
    pub at: Signal<usize>,
    pub marks: Signal<Marks>,
}

impl Shortcode {
    #[must_use]
    pub fn create() -> Self {
        Self { count: use_signal(0), at: use_signal(0), marks: use_signal(Marks::default()) }
    }

    #[must_use]
    pub fn step(self, back: bool) -> bool {
        let n = self.count.get();
        if n > 0 {
            self.at.set(if back { (self.at.get() + n - 1) % n } else { (self.at.get() + 1) % n });
        }
        n > 0
    }
}

#[component]
pub fn Shortcodes(draft: Signal<String>, list: Shortcode, inbox: Signal<Chats>, chat: usize) {
    let found = crowd(inbox, chat, |who| draft.with(|d| suggest(d, who).map(|(_, found)| found))).unwrap_or_default();
    list.count.update_untracked(|n| *n = found.len());
    let (current, tall) = (list.at.get().min(found.len().saturating_sub(1)), found.len() as f32 * ROW + 8.0);
    let shown = if found.is_empty() { "opacity-0 translate-y-2 scale-95 pointer-events-none" } else { "opacity-100 translate-y-0 scale-100" };

    rsx! {
        <div class={format!("absolute bottom-16 left-4 z-10 w-72 overflow-hidden rounded-xl border bg-[color:var(--wz-surface)] transition-[opacity,transform,height] duration-200 {shown}")} style={format!("border-color:var(--wz-border);height:{tall}px")}>
            <div class="relative p-1">
                <div class="absolute left-1 right-1 top-1 h-9 rounded-lg bg-[color:var(--wz-chip)] transition-transform duration-150" style={format!("translate:0 {}px", current as f32 * ROW)} />
                {for (at, entry) in found.into_iter().enumerate() {
                    <div class="relative h-9 flex items-center gap-3 px-3 text-sm cursor-pointer" onClick={move |_, w, _| {
                        crowd(inbox, chat, |who| commit(w, draft, list, at, who, draft.with(String::len)));
                        w.focus_input("composer");
                    }}>
                        {match entry.glyph {
                            Some(glyph) => rsx! { <span class="size-6 flex items-center justify-center text-xl">{glyph}</span> },
                            None => rsx! { <span class="size-6 rounded-full flex items-center justify-center text-xs text-white" style={swatch(&entry.name)}>{utils::initial(&entry.name)}</span> },
                        }}
                        <span class="truncate">{entry.name}</span>
                        <span class="text-xs text-[color:var(--wz-muted)]">{entry.hint}</span>
                    </div>
                }}
            </div>
        </div>
    }
}
