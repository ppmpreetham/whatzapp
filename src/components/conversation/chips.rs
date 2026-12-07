use blenderui::prelude::*;

use super::shortcode::{crowd, marks};
use crate::components::thread::Chats;

const SHAPE: &str = "inline-block rounded-md bg-white/10 px-1 -mx-1";

#[component]
fn Chip(text: String) {
    let grown = use_signal(false);
    use_effect!(move || grown.set(true), []);

    rsx! {
        <span class={format!("{SHAPE} transition-transform duration-[220ms] ease-[cubic-bezier(0.34,1.56,0.64,1)] {}", if grown.get() { "scale-100" } else { "scale-[0.6]" })}>{text}</span>
    }
}

#[component]
pub fn Chips(draft: Signal<String>, inbox: Signal<Chats>, chat: usize) {
    let text = draft.get();
    let (mut pieces, mut at) = (Vec::new(), 0);
    for (range, settled) in crowd(inbox, chat, |who| marks(&text, who)) {
        pieces.push((text[at..range.start].to_string(), None));
        pieces.push((text[range.clone()].to_string(), Some(settled)));
        at = range.end;
    }
    pieces.push((text[at..].to_string(), None));

    rsx! {
        <div class="absolute left-3.5 right-3.5 top-0 py-2.5 text-sm leading-5 whitespace-pre-wrap break-words pointer-events-none select-none text-[color:transparent]">
            {for (piece, mark) in pieces {
                {match mark {
                    Some(true) => rsx! { <span><Chip text={piece} /></span> },
                    Some(false) => rsx! { <span class={SHAPE}>{piece}</span> },
                    None => rsx! { <span>{piece}</span> },
                }}
            }}
        </div>
    }
}
