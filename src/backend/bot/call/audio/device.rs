use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, Sample, SampleFormat, SizedSample, Stream, SupportedStreamConfig, I24, U24};

macro_rules! by_format {
    ($format:expr, $run:ident($($arg:expr),*)) => {
        match $format {
            SampleFormat::I8 => $run::<i8>($($arg),*),
            SampleFormat::I16 => $run::<i16>($($arg),*),
            SampleFormat::I24 => $run::<I24>($($arg),*),
            SampleFormat::I32 => $run::<i32>($($arg),*),
            SampleFormat::I64 => $run::<i64>($($arg),*),
            SampleFormat::U8 => $run::<u8>($($arg),*),
            SampleFormat::U16 => $run::<u16>($($arg),*),
            SampleFormat::U24 => $run::<U24>($($arg),*),
            SampleFormat::U32 => $run::<u32>($($arg),*),
            SampleFormat::U64 => $run::<u64>($($arg),*),
            SampleFormat::F32 => $run::<f32>($($arg),*),
            SampleFormat::F64 => $run::<f64>($($arg),*),
            _ => None,
        }
    };
}

pub fn mic(tx: Sender<Vec<f32>>) -> Option<(Stream, f64)> {
    let device = cpal::default_host().default_input_device()?;
    let config = device.default_input_config().ok()?;
    let rate = f64::from(config.sample_rate());
    Some((by_format!(config.sample_format(), listen(&device, &config, tx))?, rate))
}

pub fn speaker(rx: Receiver<Vec<f32>>) -> Option<(Stream, f64)> {
    let device = cpal::default_host().default_output_device()?;
    let config = device.default_output_config().ok()?;
    let rate = f64::from(config.sample_rate());
    Some((by_format!(config.sample_format(), speak(&device, &config, rx))?, rate))
}

fn listen<T: SizedSample + Send + 'static>(device: &Device, config: &SupportedStreamConfig, tx: Sender<Vec<f32>>) -> Option<Stream>
where
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels());
    let stream = device
        .build_input_stream(
            config.config(),
            move |data: &[T], _| {
                tx.send(data.chunks(channels).map(|c| c.iter().map(|&s| f32::from_sample(s)).sum::<f32>() / channels as f32).collect()).ok();
            },
            |e| log::error!("mic: {e}"),
            None,
        )
        .ok()?;
    stream.play().ok()?;
    Some(stream)
}

fn speak<T: SizedSample + FromSample<f32> + Send + 'static>(device: &Device, config: &SupportedStreamConfig, rx: Receiver<Vec<f32>>) -> Option<Stream> {
    let channels = usize::from(config.channels());
    let mut queue = VecDeque::new();
    let stream = device
        .build_output_stream(
            config.config(),
            move |data: &mut [T], _| {
                while let Ok(chunk) = rx.try_recv() {
                    queue.extend(chunk);
                }
                for out in data.chunks_mut(channels) {
                    out.fill(T::from_sample(queue.pop_front().unwrap_or(0.0)));
                }
            },
            |e| log::error!("speaker: {e}"),
            None,
        )
        .ok()?;
    stream.play().ok()?;
    Some(stream)
}
