use blenderui::prelude::*;

use crate::theme;

pub fn modal(shut: impl Fn() + Copy + 'static, width: &'static str, body: impl IntoElement) -> impl IntoElement {
    rsx! {
        <div class="absolute inset-0 z-30 flex items-center justify-center" style={format!("background-color:rgba(0,0,0,0.55);{}", theme::vars())} onClick={move |_, w, _| { shut(); w.repaint(); }}>
            <div class={format!("{width} max-h-[80%] flex flex-col rounded-2xl border overflow-hidden bg-[color:var(--wz-bg)] text-[color:var(--wz-fg)]")} style="border-color:var(--wz-border)" onClick={move |_, _, cx| cx.stop_propagation()}>
                {body}
            </div>
        </div>
    }
}
