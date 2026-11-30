use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{CameraFormat, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType};
use nokhwa::Camera;

use crate::backend::call::Picture;

pub fn open(fps: u32) -> Option<Camera> {
    let wanted = CameraFormat::new_from(640, 480, FrameFormat::YUYV, fps);
    let request = RequestedFormat::with_formats(RequestedFormatType::Closest(wanted), &[FrameFormat::YUYV, FrameFormat::NV12]);
    let mut camera = Camera::new(CameraIndex::Index(0), request).ok()?;
    camera.open_stream().ok()?;
    Some(camera)
}

pub fn frame(camera: &mut Camera) -> Option<Picture> {
    let image = camera.frame().ok()?.decode_image::<RgbFormat>().ok()?;
    let (width, height) = image.dimensions();
    Some(Picture { width, height, rgba: image.pixels().flat_map(|p| [p[0], p[1], p[2], 255]).collect() })
}
