mod camera;
mod codec;
mod filter;
mod screen;

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use nokhwa::Camera;
use whatsapp_rust::async_channel::{bounded, Receiver, Sender};
use whatsapp_rust::voip::VideoFrame;

use crate::backend::call::{Filter, Picture, Side, SCREEN};

const FPS: u32 = 15;

static KEYFRAME: AtomicBool = AtomicBool::new(false);

pub fn keyframe() {
    KEYFRAME.store(true, Ordering::Relaxed);
}

pub fn open() -> (Receiver<Vec<u8>>, Sender<VideoFrame>) {
    let (tx, source) = bounded(4);
    let (sink, rx) = bounded(8);
    std::thread::spawn(move || send(&tx));
    std::thread::spawn(move || receive(&rx));
    (source, sink)
}

fn grab(camera: &mut Option<Camera>) -> Option<Picture> {
    if SCREEN.get() {
        *camera = None;
        return screen::frame();
    }
    if camera.is_none() {
        *camera = camera::open(FPS);
    }
    camera::frame(camera.as_mut()?)
}

fn send(tx: &Sender<Vec<u8>>) {
    let (mut camera, mut encoder, mut size) = (None, None, (0, 0));
    let (gap, mut last) = (Duration::from_millis(1000 / u64::from(FPS) * 9 / 10), Instant::now());
    while !tx.is_closed() {
        if SCREEN.get() {
            std::thread::sleep(gap.saturating_sub(last.elapsed()));
        }
        let Some(mut picture) = grab(&mut camera) else {
            std::thread::sleep(gap);
            continue;
        };
        if last.elapsed() < gap {
            continue;
        }
        last = Instant::now();
        filter::apply(Filter::current(), &mut picture);
        if size != (picture.width, picture.height) {
            (size, encoder) = ((picture.width, picture.height), codec::Encoder::new(FPS));
        }
        let unit = encoder.as_mut().and_then(|e| e.encode(&picture, KEYFRAME.swap(false, Ordering::Relaxed)));
        Side::Own.post(Some(picture));
        if let Some(unit) = unit {
            tx.try_send(unit).ok();
        }
    }
    Side::Own.post(None);
}

fn receive(rx: &Receiver<VideoFrame>) {
    let Some(mut decoder) = codec::Decoder::new() else { return };
    while let Ok(frame) = rx.recv_blocking() {
        if let Some(mut picture) = decoder.decode(&frame.data) {
            filter::turn(&mut picture, frame.orientation);
            Side::Peer.post(Some(picture));
        }
    }
    Side::Peer.post(None);
}
