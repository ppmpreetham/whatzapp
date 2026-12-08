use blenderui::prelude::*;

use crate::components::burn::Qr;
use crate::backend::session::Session;

const PAIRING: f32 = 384.0;

#[component]
pub fn Stepper(session: Session) {
    rsx! {
        <div class="size-full flex items-center justify-center">
            {match session {
                Session::Pairing(code) => rsx! { <Qr data={SharedString::from(code)} size={PAIRING} /> },
                Session::Failed(reason) => rsx! { <span>{reason}</span> },
                _ => rsx! { <span>"Starting..."</span> },
            }}
        </div>
    }
}
