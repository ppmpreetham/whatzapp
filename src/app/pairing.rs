use blenderui::prelude::*;

use crate::backend::session::Session;
use crate::pages::stepper::Stepper;
use crate::utils;

#[component]
pub fn Pairing(session: Session) {
    rsx! {
        <body class="m-0 size-full" style={utils::style(&[("background-color", "background"), ("color", "foreground")])}>
            <Stepper session={session} />
        </body>
    }
}
