use blenderui::prelude::*;

pub const ROW: f32 = 36.0;
pub const GROUP: f32 = 9.0;
pub const WIDTH: f32 = 192.0;
const PAD: f32 = 4.0;
const STAGGER: f32 = 0.033;

#[must_use]
pub fn height(rows: usize) -> f32 {
    ROW * rows as f32 + GROUP + 2.0 * PAD
}

pub fn popup<A: Copy + 'static>(at: (f32, f32), from: (f32, f32), head: Option<AnyElement>, rows: Vec<(A, &'static str, bool)>, pick: impl Fn(A, &mut blenderui::Window, &mut blenderui::App) + Copy + 'static) -> impl IntoElement {
    let hot = use_signal(None::<usize>);
    let split = rows.iter().position(|row| row.2).unwrap_or(rows.len());
    let glide = hot.get().map_or(0.0, |row| row as f32 * ROW + if row >= split { GROUP } else { 0.0 });

    rsx! {
        <div class="absolute inset-0 z-20 pointer-events-none">
            <motion.div key="popup" class="absolute w-48 rounded-xl border overflow-hidden bg-[color:var(--wz-surface)] pointer-events-auto" style={format!("left:{}px;top:{}px;border-color:var(--wz-border);transform-origin:{}px {}px", at.0, at.1, from.0, from.1)}
                initial={{ opacity: 0, scale: 0.9 }}
                animate={{ opacity: 1, scale: 1, transition: { duration: 0.22, ease: "power3.out" } }}
                exit={{ opacity: 0, scale: 0.9, transition: { duration: 0.15, ease: "power3.out" } }}>
                {head}
                <div class="relative p-1">
                    <motion.div class={if hot.get().is_some() { "absolute left-1 right-1 top-1 h-9 rounded-lg pointer-events-none bg-[color:var(--wz-chip)] opacity-100 transition-[opacity] duration-200" } else { "absolute left-1 right-1 top-1 h-9 rounded-lg pointer-events-none bg-[color:var(--wz-chip)] opacity-0 transition-[opacity] duration-200" }}
                        animate={{ y: glide, transition: { type: "spring", stiffness: 500, damping: 40 } }} />
                    {for (at, (act, label, danger)) in rows.into_iter().enumerate() {
                        <>
                            {(at == split && at > 0).then(|| rsx! { <div class="h-px mx-2 my-1 bg-[color:var(--wz-border)]" /> })}
                            <motion.div class={if danger { "relative h-9 px-3 flex items-center rounded-lg text-sm cursor-pointer text-[#ef4444]" } else { "relative h-9 px-3 flex items-center rounded-lg text-sm cursor-pointer" }}
                                initial={{ opacity: 0, x: 8 }}
                                animate={{ opacity: 1, x: 0, transition: { duration: 0.3, delay: STAGGER * at as f32, ease: "power3.out" } }}
                                onHover={move |on, _, _| if *on { hot.set(Some(at)) }}
                                onClick={move |_, w, cx| {
                                    pick(act, w, cx);
                                    w.repaint();
                                    cx.stop_propagation();
                                }}>{label}</motion.div>
                        </>
                    }}
                </div>
            </motion.div>
        </div>
    }
}
