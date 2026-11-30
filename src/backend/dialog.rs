use super::event::{emit, Event};

pub fn pick() {
    std::thread::spawn(|| {
        if let Some(file) = rfd::FileDialog::new().pick_file() {
            emit(Event::Picked(file.to_string_lossy().into_owned()));
        }
    });
}
