use blenderui::prelude::*;

use super::player::Player;
use crate::utils;

#[component]
pub fn Viewer(path: SharedString, view: Signal<Option<String>>) {
    rsx! {
        {if utils::is_video(&path) {
            rsx! { <Player path={path.clone()} view={view} /> }
        } else {
            rsx! {
                <motion.div class="absolute inset-0 z-30 flex items-center justify-center p-8 bg-black/90 cursor-pointer"
                    initial={{ opacity: 0 }}
                    animate={{ opacity: 1, transition: { duration: 0.25, ease: "easeOut" } }}
                    onClick={move |_, w, _| { view.set(None); w.repaint(); }}>
                    <motion.img class="size-full object-contain" src={path.clone()}
                        initial={{ scale: 0.92, opacity: 0 }}
                        animate={{ scale: 1, opacity: 1, transition: { type: "spring", stiffness: 320, damping: 36 } }} />
                </motion.div>
            }
        }}
    }
}
