use std::sync::atomic::{AtomicU8, Ordering};

use strum::{FromRepr, IntoStaticStr};

static FILTER: AtomicU8 = AtomicU8::new(0);

#[derive(Clone, Copy, PartialEq, Eq, FromRepr, IntoStaticStr)]
#[repr(u8)]
pub enum Filter {
    Normal,
    Gray,
    Sepia,
    Invert,
    Mirror,
}

impl Filter {
    #[must_use]
    pub fn current() -> Self {
        Self::from_repr(FILTER.load(Ordering::Relaxed)).unwrap_or(Self::Normal)
    }

    pub fn cycle() {
        FILTER.store(Self::from_repr(Self::current() as u8 + 1).unwrap_or(Self::Normal) as u8, Ordering::Relaxed);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Incoming,
    Calling,
    Active(u64),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Video {
    Off,
    Asked,
    On,
}

#[derive(Clone)]
pub struct Call {
    pub peer: String,
    pub phase: Phase,
    pub muted: bool,
    pub video: Video,
    pub filter: Filter,
}

impl Call {
    #[must_use]
    pub fn new(peer: &str, phase: Phase) -> Self {
        Self { peer: peer.into(), phase, muted: false, video: Video::Off, filter: Filter::current() }
    }
}

pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub enum Side {
    Peer,
    Own,
}

#[derive(Clone)]
pub enum Act {
    Dial { peer: String, video: bool },
    Answer,
    Hangup,
    Mute,
    Video,
    Filter,
}
