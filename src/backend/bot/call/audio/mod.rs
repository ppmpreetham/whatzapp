mod device;
mod resample;

use std::sync::mpsc;
use std::time::Duration;

use cpal::Sample;
use resample::Resampler;
use sonora::config::{EchoCanceller, GainController2, NoiseSuppression};
use sonora::{AudioProcessing, Config, StreamConfig};
use whatsapp_rust::async_channel::{bounded, Receiver, Sender};

use crate::backend::call::NOISE;

const RATE: f64 = 16_000.0;
const FRAME: usize = 960;
const CHUNK: usize = 160;
const DEPTH: usize = 16;

pub fn open() -> (Receiver<Vec<i16>>, Sender<Vec<i16>>) {
    let (mic_tx, mic) = bounded(DEPTH);
    let (speaker, heard) = bounded(DEPTH);
    std::thread::spawn(move || run(&mic_tx, &heard));
    (mic, speaker)
}

fn run(out: &Sender<Vec<i16>>, heard: &Receiver<Vec<i16>>) {
    let ((raw_tx, raw), (play_tx, play)) = (mpsc::channel(), mpsc::channel());
    let (input, output) = (device::mic(raw_tx), device::speaker(play));
    if input.is_none() || output.is_none() {
        log::warn!("call audio: microphone {}, speaker {}", input.is_some(), output.is_some());
    }
    let mut down = input.as_ref().map(|(_, rate)| Resampler::new(*rate, RATE));
    let mut up = output.as_ref().map(|(_, rate)| Resampler::new(RATE, *rate));
    let (mut apm, mut noisy) = (processing(true), true);
    let (mut pending, mut frame) = (Vec::<i16>::new(), Vec::<i16>::with_capacity(FRAME));
    let mut scratch = [0i16; CHUNK];

    while !out.is_closed() {
        if NOISE.get() != noisy {
            noisy = !noisy;
            apm.apply_config(config(noisy));
        }
        while let Ok(chunk) = raw.try_recv() {
            let Some(down) = down.as_mut() else { break };
            pending.extend(down.push(&chunk).into_iter().map(i16::from_sample));
            while pending.len() >= CHUNK {
                let mut clean = [0i16; CHUNK];
                apm.process_capture_i16(&pending[..CHUNK], &mut clean).ok();
                pending.drain(..CHUNK);
                frame.extend(clean);
                if frame.len() >= FRAME {
                    out.try_send(std::mem::replace(&mut frame, Vec::with_capacity(FRAME))).ok();
                }
            }
        }
        while let Ok(voice) = heard.try_recv() {
            for chunk in voice.as_chunks::<CHUNK>().0 {
                apm.process_render_i16(chunk, &mut scratch).ok();
            }
            if let Some(up) = up.as_mut() {
                play_tx.send(up.push(&voice.iter().map(|&s| f32::from_sample(s)).collect::<Vec<_>>())).ok();
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    drop((input, output));
}

fn config(noise: bool) -> Config {
    Config {
        echo_canceller: Some(EchoCanceller::default()),
        noise_suppression: noise.then(NoiseSuppression::default),
        gain_controller2: Some(GainController2::default()),
        ..Config::default()
    }
}

fn processing(noise: bool) -> AudioProcessing {
    AudioProcessing::builder().config(config(noise)).capture_config(StreamConfig::new(16_000, 1)).render_config(StreamConfig::new(16_000, 1)).build()
}
