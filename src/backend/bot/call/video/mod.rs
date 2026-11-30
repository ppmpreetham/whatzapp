mod camera;
mod codec;
mod filter;

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use whatsapp_rust::async_channel::{bounded, Receiver, Sender};
use whatsapp_rust::voip::VideoFrame;

use crate::backend::call::{Filter, Side};
use crate::backend::event::{emit, Event};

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

fn send(tx: &Sender<Vec<u8>>) {
    let Some(mut camera) = camera::open(FPS) else { return };
    let (mut encoder, gap, mut last) = (codec::Encoder::new(FPS), Duration::from_millis(1000 / u64::from(FPS)), Instant::now());
    while !tx.is_closed() {
        let Some(mut picture) = camera::frame(&mut camera) else { break };
        if last.elapsed() < gap {
            continue;
        }
        last = Instant::now();
        filter::apply(Filter::current(), &mut picture);
        let unit = encoder.as_mut().and_then(|e| e.encode(&picture, KEYFRAME.swap(false, Ordering::Relaxed)));
        emit(Event::Picture(Side::Own, Some(picture)));
        if let Some(unit) = unit {
            tx.try_send(unit).ok();
        }
    }
    emit(Event::Picture(Side::Own, None));
}

fn receive(rx: &Receiver<VideoFrame>) {
    let Some(mut decoder) = codec::Decoder::new() else { return };
    while let Ok(frame) = rx.recv_blocking() {
        if let Some(picture) = decoder.decode(&frame.data) {
            emit(Event::Picture(Side::Peer, Some(picture)));
        }
    }
    emit(Event::Picture(Side::Peer, None));
}
