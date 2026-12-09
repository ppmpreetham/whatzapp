use bitflags::bitflags;

use super::event::since_epoch;
use super::kind::Kind;
use super::link::Link;
use super::poll::Poll;
use super::quote::Quote;
use super::media::Media;

pub const ME: &str = "me";

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, strum::FromRepr)]
#[repr(u8)]
pub enum State {
    #[default]
    None,
    Sending,
    Sent,
    Delivered,
    Read,
    Failed,
}

impl State {
    pub const fn sent(self) -> bool {
        matches!(self, Self::Sent | Self::Delivered | Self::Read)
    }

    pub fn advance(self, next: Self) -> Self {
        match (self, next) {
            (Self::Failed, next) => next,
            (current, Self::Failed) if current.sent() => current,
            (_, Self::Failed) => Self::Failed,
            (current, next) => current.max(next),
        }
    }
}

impl Row {
    pub fn sending(id: String, text: String) -> Self {
        Self { mine: true, id, text, ts: since_epoch().as_secs(), state: State::Sending, ..Self::default() }
    }
}

bitflags! {
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Flags: u8 {
        const ARCHIVED = 1;
        const PINNED = 1 << 1;
        const MUTED = 1 << 2;
        const LOCKED = 1 << 3;
    }
}

impl Flags {
    pub const NONE: (Self, Self) = (Self::empty(), Self::empty());

    #[must_use]
    pub const fn when(self, on: bool) -> Self {
        if on { self } else { Self::empty() }
    }

    #[must_use]
    pub const fn pair(self, on: bool) -> (Self, Self) {
        (self.when(on), self)
    }

    #[must_use]
    pub fn known(self, mask: Self, flag: Self) -> Option<bool> {
        mask.contains(flag).then(|| self.contains(flag))
    }
}

pub const DELETED: &str = "This message was deleted";
pub const EVERYONE: &str = "all";

#[derive(Clone, Default)]
pub struct Member {
    pub jid: String,
    pub name: String,
    pub label: String,
    pub admin: bool,
    pub me: bool,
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
    pub edited: bool,
    pub media: Option<Media>,
    pub link: Option<Link>,
    pub poll: Option<Poll>,
    pub quote: Option<Quote>,
    pub mentions: Vec<String>,
    pub reactions: Vec<(String, u32)>,
    pub state: State,
}
