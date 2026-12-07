use blenderui::prelude::*;

use super::shortcode::{Mark, Marks};

const TINT: &str = "background-color:rgba(255,255,255,0.14)";

#[component]
fn Chip(mark: Mark) {
    let grown = use_signal(false);
    use_effect!(move || grown.set(true), []);
    let Mark { at: (x, y), size: (w, h), settled, .. } = mark;
    let pop = if !settled || grown.get() { "scale-100" } else { "scale-[0.6]" };

    rsx! {
        <span class={format!("absolute rounded-md transition-transform duration-[220ms] ease-[cubic-bezier(0.34,1.56,0.64,1)] {pop}")} style={format!("{TINT};left:{}px;top:{y}px;width:{}px;height:{h}px", x - 4.0, w + 8.0)} />
    }
}

#[component]
pub fn Chips(draft: Signal<String>, marks: Signal<Marks>) {
    let shown = marks.with(|m| if draft.with(|d| *d == m.text) { m.items.clone() } else { Vec::new() });

    rsx! {
        <div class="absolute left-3.5 top-0 pointer-events-none select-none">
            {for mark in shown {
                <Chip mark={mark} />
            }}
        </div>
    }
}
