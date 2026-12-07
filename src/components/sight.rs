use blenderui::prelude::*;

#[component]
pub fn Sight(path: SharedString, mime: SharedString, icon: SharedString, class: SharedString, still: bool) {
    rsx! {
        {if mime.starts_with("image/") {
            rsx! { <div class="size-full rounded-md overflow-hidden"><img class={class} src={path} /></div> }
        } else if mime.starts_with("video/") {
            if still {
                rsx! { <div class="size-full rounded-md overflow-hidden"><video class={class} src={path} autoPlay="false" muted /></div> }
            } else {
                rsx! { <div class="size-full rounded-md overflow-hidden"><video class={class} src={path} muted loop /></div> }
            }
        } else {
            rsx! { <img src={icon} width="28" height="28" /> }
        }}
    }
}
