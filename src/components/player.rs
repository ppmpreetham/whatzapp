use std::rc::Rc;
use std::time::{Duration, Instant};

use blenderui::motion::use_motion_value;
use blenderui::prelude::*;
use blenderui::{vars, Video, VideoState};

use crate::backend::kind::Kind;

const STEP: Duration = Duration::from_millis(120);
const LIMIT: Duration = Duration::from_millis(500);
const SETTLE: Duration = Duration::from_millis(1500);
const NEAR: f64 = 0.7;

fn fraction(w: &blenderui::Window, x: f32) -> Option<f64> {
    let bar = w.bounds_of("seek")?;
    Some(f64::from(((x - bar.origin.x) / bar.size.width).clamp(0.0, 1.0)))
}

#[component]
pub fn Clip(path: SharedString, autoplay: bool) {
    let looped = Kind::gif(path.as_ref());
    let clip = use_signal(use_memo(|| Video::new(&path).map(|v| {
        if !autoplay { v.pause(); }
        v.set_loop(looped);
        v.set_muted(looped);
        Rc::new(v)
    }), (path.clone(), autoplay)));
    let (beat, scrub, held, last, aim) = (use_motion_value(0.0), use_signal(None::<(f64, Instant)>), use_signal(None::<bool>), use_signal(Instant::now()), use_signal(0.0));
    let _ = beat.get();
    use_effect!(move || { beat.animate(1.0, vars! { duration: 3600.0, ease: "none" }); }, []);
    let run = move |on: bool| clip.with(|c| c.iter().for_each(|c| if on { c.play() } else { c.pause() }));
    let seek = move |at: f64| {
        clip.with(|c| c.iter().for_each(|c| c.seek(Duration::from_secs_f64(at))));
        aim.set(at);
        last.set(Instant::now());
    };
    let (time, total, playing) = clip.with(|c| c.as_ref().map_or((0.0, 1.0, false), |c| (c.time().as_secs_f64(), c.duration().map_or(1.0, |d| d.as_secs_f64().max(1.0)), c.state() == VideoState::Playing)));
    let pending = scrub.get().filter(|(at, since)| held.get().is_some() || ((time - at * total).abs() > 0.6 && since.elapsed() < SETTLE));
    let shown = pending.map_or(time, |(at, _)| at * total);
    let (now, end) = (shown as u32, total as u32);

    rsx! {
        <div class="size-full flex flex-col"
             onPointerMove={move |e, w, _| {
                 if let (Some(_), true, Some(at)) = (held.get(), e.buttons & 1 != 0, fraction(w, e.position.x.0)) {
                     scrub.set(Some((at, Instant::now())));
                     let landed = (time - aim.get()).abs() < NEAR || last.get().elapsed() >= LIMIT;
                     if landed && last.get().elapsed() >= STEP {
                         seek(at * total);
                     }
                 }
             }}
             onPointerUp={move |_, _, _| {
                 if let (Some(was), Some((at, _))) = (held.get(), scrub.get()) {
                     if (aim.get() - at * total).abs() > 0.3 {
                         seek(at * total);
                     }
                     run(was);
                     scrub.set(Some((at, Instant::now())));
                     held.set(None);
                 }
             }}>
            <div class="flex-1 min-h-0 flex items-center justify-center p-6 cursor-pointer" onClick={move |_, w, _| { run(!playing); w.repaint(); }}>
                {match clip.get() {
                    Some(c) => rsx! { {video().video(c).size_full()} },
                    None => rsx! { <div /> },
                }}
            </div>
            <div class="shrink-0 h-14 px-6 flex items-center gap-4 text-white">
                <div class="size-9 rounded-full flex items-center justify-center cursor-pointer bg-white/15" onClick={move |_, w, _| { run(!playing); w.repaint(); }}>
                    <img src={if playing { "public/icons/audio/pause.svg" } else { "public/icons/audio/play.svg" }} width="16" height="16" />
                </div>
                <div id="seek" class="flex-1 h-5 flex items-center cursor-pointer" onPointerDown={move |e, w, _| {
                    if let Some(at) = fraction(w, e.position.x.0) {
                        held.set(Some(playing));
                        run(false);
                        seek(at * total);
                        scrub.set(Some((at, Instant::now())));
                    }
                }}>
                    <div class="w-full h-1.5 rounded-full bg-white/20">
                        <div class="h-full rounded-full bg-white" style={format!("width:{}%", (shown / total * 100.0).min(100.0))} />
                    </div>
                </div>
                <span class="text-xs tabular-nums">{format!("{}:{:02} / {}:{:02}", now / 60, now % 60, end / 60, end % 60)}</span>
            </div>
        </div>
    }
}

#[component]
pub fn Player(path: SharedString, view: Signal<Option<String>>) {
    rsx! {
        <div class="absolute inset-0 z-30 bg-black/90">
            <Clip path={path} autoplay={true} />
            <div class="absolute top-4 right-4 size-9 rounded-full flex items-center justify-center cursor-pointer bg-white/15" onClick={move |_, w, _| { view.set(None); w.repaint(); }}>
                <img src="public/icons/close.svg" width="16" height="16" />
            </div>
        </div>
    }
}
