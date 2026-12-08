use std::fs::File;

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::{MediaSourceStream, MediaSourceStreamOptions};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

const BARS: usize = 64;

pub fn read(path: &str) -> Option<(Vec<u8>, u32)> {
    let stream = MediaSourceStream::new(Box::new(File::open(path).ok()?), MediaSourceStreamOptions::default());
    let mut format = symphonia::default::get_probe().format(&Hint::new(), stream, &FormatOptions::default(), &MetadataOptions::default()).ok()?.format;
    let track = format.default_track()?;
    let (id, rate) = (track.id, track.codec_params.sample_rate?);
    let mut decoder = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default()).ok()?;
    let (mut peaks, mut samples, mut buffer) = (Vec::new(), 0u64, None::<SampleBuffer<f32>>);
    let mut channels = 1;
    while let Ok(packet) = format.next_packet() {
        if packet.track_id() != id {
            continue;
        }
        let Ok(decoded) = decoder.decode(&packet) else { continue };
        channels = decoded.spec().channels.count();
        let heard = buffer.get_or_insert_with(|| SampleBuffer::new(decoded.capacity() as u64, *decoded.spec()));
        heard.copy_interleaved_ref(decoded);
        peaks.push((heard.samples().iter().map(|s| s * s).sum::<f32>() / heard.samples().len().max(1) as f32).sqrt());
        samples += heard.samples().len() as u64;
    }
    let top = peaks.iter().copied().fold(f32::EPSILON, f32::max);
    let bars = (0..BARS).map(|bar| {
        let part = &peaks[bar * peaks.len() / BARS..((bar + 1) * peaks.len() / BARS).max(bar * peaks.len() / BARS + 1).min(peaks.len())];
        (part.iter().sum::<f32>() / part.len() as f32 / top * 100.0) as u8
    });
    (!peaks.is_empty()).then(|| (bars.collect(), (samples / (channels as u64 * u64::from(rate))) as u32))
}

