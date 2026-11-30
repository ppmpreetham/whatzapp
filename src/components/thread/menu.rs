use blenderui::prelude::*;

use super::dock::Anchor;

const ITEM: &str = "px-3 py-2 text-sm cursor-pointer hover:bg-[color:var(--wz-chip)]";

#[derive(Clone)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub anchor: Option<Anchor>,
}

#[component]
pub fn Menu(spot: Spot, menu: Signal<Option<Spot>>, open: Signal<Option<Anchor>>) {
    let react = spot.anchor.is_some();

    rsx! {
        <div class="absolute inset-0 z-20" onClick={move |_, w, _| { menu.set(None); w.repaint(); }}>
            <div class="absolute w-40 py-1 rounded-lg border bg-[color:var(--wz-surface)]" style={format!("left:{}px;top:{}px;border-color:var(--wz-border)", spot.x, spot.y)}>
                {if react { rsx! { <div class={ITEM} onClick={move |_, w, cx| { if let Some(s) = menu.update_untracked(Option::take) { open.set(s.anchor); } menu.set(None); w.repaint(); cx.stop_propagation(); }}>"React"</div> } } else { rsx! { <div /> } }}
                <div class={ITEM} onClick={move |_, w, cx| { if let Some(s) = menu.update_untracked(Option::take) { w.write_clipboard(&s.text); } menu.set(None); w.repaint(); cx.stop_propagation(); }}>"Copy"</div>
            </div>
        </div>
    }
}
