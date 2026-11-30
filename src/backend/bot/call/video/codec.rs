use openh264::decoder::Decoder as Inner;
use openh264::encoder::{BitRate, Encoder as Outer, EncoderConfig, FrameRate, IntraFramePeriod, Level, Profile, RateControlMode, SpsPpsStrategy, UsageType};
use openh264::formats::{RgbaSliceU8, YUVBuffer, YUVSource};
use openh264::OpenH264API;

use crate::backend::call::Picture;

pub struct Encoder(Outer);

impl Encoder {
    pub fn new(fps: u32) -> Option<Self> {
        let config = EncoderConfig::new()
            .usage_type(UsageType::CameraVideoRealTime)
            .profile(Profile::Baseline)
            .level(Level::Level_3_1)
            .bitrate(BitRate::from_bps(600_000))
            .max_frame_rate(FrameRate::from_hz(fps as f32))
            .rate_control_mode(RateControlMode::Bitrate)
            .skip_frames(false)
            .sps_pps_strategy(SpsPpsStrategy::ConstantId)
            .intra_frame_period(IntraFramePeriod::from_num_frames(fps * 2));
        Outer::with_api_config(OpenH264API::from_source(), config).ok().map(Self)
    }

    pub fn encode(&mut self, picture: &Picture, keyframe: bool) -> Option<Vec<u8>> {
        if keyframe {
            self.0.force_intra_frame();
        }
        let yuv = YUVBuffer::from_rgba8_source(RgbaSliceU8::new(&picture.rgba, (picture.width as usize, picture.height as usize)));
        let mut data = Vec::new();
        self.0.encode(&yuv).ok()?.write_vec(&mut data);
        (!data.is_empty()).then_some(data)
    }
}

pub struct Decoder(Inner);

impl Decoder {
    pub fn new() -> Option<Self> {
        Inner::new().ok().map(Self)
    }

    pub fn decode(&mut self, unit: &[u8]) -> Option<Picture> {
        let yuv = self.0.decode(unit).ok()??;
        let (width, height) = yuv.dimensions();
        let mut rgba = vec![0; width * height * 4];
        yuv.write_rgba8(&mut rgba);
        Some(Picture { width: width as u32, height: height as u32, rgba })
    }
}
