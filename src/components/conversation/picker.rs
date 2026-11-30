use blenderui::prelude::*;
use emojis::{Emoji, EmojiVersion, Group, SkinTone};

use crate::backend::attachment::Attachment;
use crate::components::thread::{choose, Anchor};

#[derive(Clone, Copy)]
pub enum Pick {
    Draft(Signal<String>, &'static str),
    Caption(Signal<Vec<Attachment>>, usize),
    React(Signal<Option<Anchor>>),
}

impl Pick {
    fn run(self, emoji: &'static str, w: &mut blenderui::Window) {
        match self {
            Self::Draft(draft, input) => {
                draft.set(format!("{}{emoji}", draft.get()));
                w.focus_input(input);
            }
            Self::Caption(files, at) => {
                files.update(|all| {
                    if let Some(file) = all.get_mut(at) {
                        file.caption.push_str(emoji);
                    }
                });
                w.focus_input("caption");
            }
            Self::React(open) => choose(open, emoji),
        }
    }
}

const NEWEST: EmojiVersion = EmojiVersion::new(15, 0);
const COLUMNS: usize = 8;
const CELL: f32 = 36.0;

pub(super) fn supported(e: &Emoji) -> bool {
    e.emoji_version() <= NEWEST && e.skin_tone().is_none_or(|t| t == SkinTone::Default)
}

fn matching(group: Option<Group>, query: &str) -> Vec<&'static str> {
    let query = query.trim().to_lowercase();
    emojis::iter()
        .filter(|e| supported(e))
        .filter(|e| if query.is_empty() { group.is_none_or(|g| e.group() == g) } else { e.name().contains(&query) || e.shortcodes().any(|s| s.contains(&query)) })
        .map(Emoji::as_str)
        .collect()
}

#[component]
pub fn Picker(pick: Pick, group: Signal<Option<Group>>, query: Signal<String>, field: SharedString) {
    let shown = matching(group.get(), &query.get());
    let rows = shown.len().div_ceil(COLUMNS);
    let grid = format!("{field}-grid");

    rsx! {
        <div class="w-[304px] h-[340px] flex flex-col gap-2 p-2 rounded-lg border bg-[color:var(--wz-surface)]" style="border-color:var(--wz-border)">
            <label class="shrink-0 flex items-center h-9 px-3.5 rounded-[18px] bg-[color:var(--wz-chip)]">
                <textarea id={field.to_string()} class="flex-1 min-w-0 bg-transparent border-none outline-none resize-none text-sm leading-5 text-[color:var(--wz-fg)]" rows="1" live="true" placeholder="Search emoji" value={query.get()}
                          onInput={move |e| query.set(e.value.replace(['\n', '\t'], ""))} />
            </label>
            <div class="shrink-0 flex">
                {for tab in std::iter::once(None).chain(Group::iter().map(Some)) {
                    <div class={if query.get().is_empty() && group.get() == tab { "size-6 shrink-0 rounded-md flex items-center justify-center text-sm cursor-pointer bg-[color:var(--wz-chip)]" } else { "size-6 shrink-0 rounded-md flex items-center justify-center text-sm cursor-pointer" }} onClick={move |_, _, _| { group.set(tab); query.set(String::new()); }}>
                        {tab.and_then(|g| g.emojis().next()).map_or("\u{2728}", Emoji::as_str)}
                    </div>
                }}
            </div>
            {match rows {
                0 => rsx! { <div class="flex-1 flex items-center justify-center text-sm text-[color:var(--wz-muted)]">"No emoji found"</div> },
                _ => rsx! {
                    {uniform_list(grid, rows, move |range, _, _| {
                        range.map(|row| {
                            let cells = &shown[row * COLUMNS..((row + 1) * COLUMNS).min(shown.len())];
                            rsx! {
                                <div class="flex">
                                    {for &emoji in cells {
                                        <div class="size-9 shrink-0 rounded-md flex items-center justify-center text-xl cursor-pointer hover:bg-[color:var(--wz-chip)]" onClick={move |_, w, _| pick.run(emoji, w)}>
                                            {emoji}
                                        </div>
                                    }}
                                </div>
                            }
                        }).collect::<Vec<_>>()
                    }).item_height(px(CELL)).flex_1().min_h_0()}
                },
            }}
        </div>
    }
}
