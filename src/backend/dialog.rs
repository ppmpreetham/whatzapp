use super::attachment::Attachment;
use super::kind::Kind;

pub fn pick(kind: Kind) {
    std::thread::spawn(move || {
        let dialog = match kind {
            Kind::Image => rfd::FileDialog::new().add_filter("Photos", &["jpg", "jpeg", "png", "gif", "webp"]),
            Kind::Audio => rfd::FileDialog::new().add_filter("Audio", &["ogg", "opus", "mp3", "m4a", "aac", "wav", "flac"]),
            Kind::Video => rfd::FileDialog::new().add_filter("Videos", &["mp4", "mov", "mkv", "webm", "avi", "3gp"]),
            _ => rfd::FileDialog::new(),
        };
        if let Some(file) = dialog.pick_file() {
            Attachment::offer(file.to_string_lossy().into_owned());
        }
    });
}
