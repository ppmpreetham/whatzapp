use blenderui::prelude::*;

use super::picker::supported;

const REACH: usize = 32;
const MOST: usize = 8;

pub fn word(text: &str) -> Option<&str> {
    let mut from = text.len().saturating_sub(REACH);
    while !text.is_char_boundary(from) {
        from += 1;
    }
    let at = from + text[from..].rfind(':')?;
    let word = &text[at + 1..];
    let fresh = text[..at].chars().next_back().is_none_or(char::is_whitespace);
    (fresh && word.len() >= 2 && word.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'+' | b'-'))).then_some(word)
}

fn matches(word: &str) -> Vec<(&'static str, &'static str)> {
    let word = word.to_lowercase();
    let mut found: Vec<_> = emojis::iter().filter(|e| supported(e)).filter_map(|e| Some((e.as_str(), e.shortcodes().find(|s| s.starts_with(&word))?))).collect();
    found.sort_by_key(|(_, code)| code.len());
    found.truncate(MOST);
    found
}

fn complete(text: &str, word: &str, emoji: &str) -> String {
    format!("{}{emoji}", &text[..text.len() - word.len() - 1])
}

pub fn accept(text: &str, nth: usize) -> Option<String> {
    let word = word(text)?;
    matches(word).get(nth).map(|(emoji, _)| complete(text, word, emoji))
}

#[derive(Clone, Copy)]
pub struct Shortcode {
    count: Signal<usize>,
    pub at: Signal<usize>,
}

impl Shortcode {
    #[must_use]
    pub fn create() -> Self {
        Self { count: use_signal(0), at: use_signal(0) }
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
pub fn Shortcodes(draft: Signal<String>, list: Shortcode) {
    let found = draft.with(|d| word(d).map(matches)).unwrap_or_default();
    list.count.update_untracked(|n| *n = found.len());
    let current = list.at.get().min(found.len().saturating_sub(1));

    rsx! {
        {match found.is_empty() {
            true => rsx! { <div class="absolute" /> },
            false => rsx! {
                <div class="absolute bottom-16 left-4 z-10 w-72 overflow-hidden rounded-lg border bg-[color:var(--wz-surface)]" style="border-color:var(--wz-border)">
                    {for (at, (emoji, code)) in found.into_iter().enumerate() {
                        <div class={if at == current { "flex items-center gap-3 px-3 py-1.5 text-sm cursor-pointer bg-[color:var(--wz-chip)]" } else { "flex items-center gap-3 px-3 py-1.5 text-sm cursor-pointer hover:bg-[color:var(--wz-chip)]" }}
                             onClick={move |_, w, _| {
                                 if let Some(done) = draft.with(|d| word(d).map(|word| complete(d, word, emoji))) {
                                     draft.set(done);
                                 }
                                 w.focus_input("composer");
                             }}>
                            <span class="text-xl">{emoji}</span>
                            <span>{format!(":{code}:")}</span>
                        </div>
                    }}
                </div>
            },
        }}
    }
}
