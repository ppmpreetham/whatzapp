use blenderui::prelude::*;

use super::thread::{name as called, swatch};
use crate::{storage::avatars, utils};

#[component]
pub fn Dot(jid: String, size: f32, style: String) {
    let name = called(&jid);
    let picture = avatars::find(&jid);

    rsx! {
        <span class="shrink-0 rounded-full overflow-hidden flex items-center justify-center text-white" style={format!("{};box-sizing:border-box;width:{size}px;height:{size}px;font-size:{}px;{style}", swatch(&name), size * 0.4)}>
            {match picture {
                Some(path) => rsx! { <img class="size-full" src={path} /> },
                None => rsx! { <span>{utils::initial(&name)}</span> },
            }}
        </span>
    }
}
