use super::kind::Kind;
use super::link::Link;
use super::poll::Poll;
use super::quote::Quote;
use super::media::Media;

pub const ME: &str = "me";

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

pub const DELETED: &str = "This message was deleted";
pub const EVERYONE: &str = "all";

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
    pub edited: bool,
    pub media: Option<Media>,
    pub link: Option<Link>,
    pub poll: Option<Poll>,
    pub quote: Option<Quote>,
    pub reactions: Vec<(String, u32)>,
    pub state: State,
}
