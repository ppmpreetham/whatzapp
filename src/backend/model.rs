use super::kind::Kind;
use super::link::Link;
use super::media::Media;

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, strum::FromRepr)]
#[repr(u8)]
pub enum State {
    #[default]
    None,
    Pending,
    Sent,
    Delivered,
    Read,
}

#[derive(Default)]
pub struct Row {
    pub mine: bool,
    pub kind: Kind,
    pub by: String,
    pub from: String,
    pub text: String,
    pub id: String,
    pub ts: u64,
    pub pin: bool,
    pub media: Option<Media>,
    pub link: Option<Link>,
    pub reactions: Vec<(String, u32)>,
    pub state: State,
}
