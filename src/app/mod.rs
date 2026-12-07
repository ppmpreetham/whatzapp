mod banner;
mod follow;
mod home;
mod keys;
mod overlay;
mod pairing;
mod phone;
mod pump;
mod shell;

use blenderui::prelude::*;
use blenderui::UiSender;

use crate::backend::session::Session;
use crate::hub::Hub;
use pairing::Pairing;
use home::Home;

#[component]
pub fn App(ui: UiSender) {
    let hub = Hub::create();
    let follower = ui.clone();
    use_effect!(move || pump::start(ui, hub), []);
    use_effect!(move || follow::selection(&follower, hub), [hub.selected.get()]);

    rsx! {
        <div class="size-full">
            {match hub.session.get() {
                Session::Online { offline } => rsx! { <Home hub={hub} offline={offline} /> },
                other => rsx! { <Pairing session={other} /> },
            }}
        </div>
    }
}
