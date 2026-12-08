use strum::{Display, FromRepr};

use super::poll::poll;
use whatsapp_rust::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Display, FromRepr)]
#[repr(u8)]
pub enum Kind {
    #[default]
    Text,
    #[strum(to_string = "Photo")]
    Image,
    Poll,
    Sticker,
    Contact,
    Document,
    Video,
    Event,
    Payment,
    Location,
    #[strum(to_string = "GIF")]
    Gif,
    Audio,
    #[strum(to_string = "Video note")]
    VideoNote,
}

impl Kind {
    pub const fn attached(self) -> bool {
        self.pictured() || self.filed()
    }

    pub const fn clip(self) -> bool {
        matches!(self, Self::Video | Self::Gif)
    }

    pub fn file(self, mime: &str) -> String {
        let base = mime.split(';').next().unwrap_or_default();
        format!("{}.{}", self.to_string().to_lowercase(), mime_guess::get_mime_extensions_str(base).and_then(|e| e.first()).copied().unwrap_or("bin"))
    }

    pub fn gif(path: &str) -> bool {
        std::path::Path::new(path).file_stem().and_then(|stem| stem.to_str()).is_some_and(|stem| stem.eq_ignore_ascii_case(&Self::Gif.to_string()))
    }

    pub const fn pictured(self) -> bool {
        self.clip() || matches!(self, Self::Image | Self::Sticker)
    }

    pub const fn filed(self) -> bool {
        self.clip() || matches!(self, Self::Document | Self::Audio)
    }

    pub fn of(m: &wa::Message) -> Option<Self> {
        let gif = m.video_message.as_option().and_then(|v| v.gif_playback).unwrap_or(false);
        [
            (m.text_content().is_some(), Self::Text),
            (m.image_message.as_option().is_some(), Self::Image),
            (gif, Self::Gif),
            (m.video_message.as_option().is_some(), Self::Video),
            (m.ptv_message.as_option().is_some(), Self::VideoNote),
            (m.audio_message.as_option().is_some(), Self::Audio),
            (m.sticker_message.as_option().is_some(), Self::Sticker),
            (m.document_message.as_option().is_some() || m.document_with_caption_message.as_option().is_some(), Self::Document),
            (m.contact_message.as_option().is_some() || m.contacts_array_message.as_option().is_some(), Self::Contact),
            (m.location_message.as_option().is_some() || m.live_location_message.as_option().is_some(), Self::Location),
            (poll(m).is_some(), Self::Poll),
            (m.event_message.as_option().is_some(), Self::Event),
            (m.send_payment_message.as_option().is_some() || m.request_payment_message.as_option().is_some() || m.payment_invite_message.as_option().is_some(), Self::Payment),
        ]
        .into_iter()
        .find_map(|(hit, kind)| hit.then_some(kind))
    }
}
