use blenderui::prelude::*;

#[component]
pub fn Viewer(path: SharedString, view: Signal<Option<String>>) {
    rsx! {
        <motion.div class="absolute inset-0 z-30 flex items-center justify-center p-8 bg-black/90 cursor-pointer"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1, transition: { duration: 0.25, ease: "easeOut" } }}
            onClick={move |_, w, _| { view.set(None); w.repaint(); }}>
            <motion.img class="size-full object-contain" src={path}
                initial={{ scale: 0.92, opacity: 0 }}
                animate={{ scale: 1, opacity: 1, transition: { type: "spring", stiffness: 320, damping: 36 } }} />
        </motion.div>
    }
}
