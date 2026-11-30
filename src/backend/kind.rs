use strum::{Display, FromRepr};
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
            (m.poll_creation_message.as_option().is_some() || m.poll_creation_message_v2.as_option().is_some() || m.poll_creation_message_v3.as_option().is_some() || m.poll_creation_message_v5.as_option().is_some() || m.poll_creation_message_v6.as_option().is_some(), Self::Poll),
            (m.event_message.as_option().is_some(), Self::Event),
            (m.send_payment_message.as_option().is_some() || m.request_payment_message.as_option().is_some() || m.payment_invite_message.as_option().is_some(), Self::Payment),
        ]
        .into_iter()
        .find_map(|(hit, kind)| hit.then_some(kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stored_numbers_and_placeholder_names_stay_put() {
        assert_eq!(Kind::Image as u8, 1);
        assert_eq!(Kind::from_repr(2), Some(Kind::Poll));
        assert_eq!(format!("[{}] [{}]", Kind::Gif, Kind::VideoNote), "[GIF] [Video note]");
    }

    #[test]
    fn an_empty_message_has_no_kind() {
        assert_eq!(Kind::of(&wa::Message::default()), None);
    }
}
