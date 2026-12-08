use blenderui::prelude::*;

#[component]
pub fn Sight(path: SharedString, mime: SharedString, icon: SharedString, class: SharedString) {
    rsx! {
        {if mime.starts_with("image/") {
            rsx! { <div class="size-full rounded-md overflow-hidden"><img class={class} src={path} /></div> }
        } else {
            rsx! { <img src={icon} width="28" height="28" /> }
        }}
    }
}
