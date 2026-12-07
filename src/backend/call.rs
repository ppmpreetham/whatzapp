use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use strum::{FromRepr, IntoStaticStr};

use super::event::{emit, Event};

static FILTER: AtomicU8 = AtomicU8::new(0);
pub static NOISE: Switch = Switch::new(true);
pub static SCREEN: Switch = Switch::new(false);
static FRAMES: [Mutex<Option<Picture>>; 2] = [Mutex::new(None), Mutex::new(None)];

pub struct Switch(AtomicBool);

impl Switch {
    #[must_use]
    pub const fn new(on: bool) -> Self {
        Self(AtomicBool::new(on))
    }

    pub fn get(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    pub fn flip(&self) {
        self.0.fetch_xor(true, Ordering::Relaxed);
    }
}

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
    pub noise: bool,
    pub screen: bool,
}

impl Call {
    #[must_use]
    pub fn new(peer: &str, phase: Phase) -> Self {
        Self { peer: peer.into(), phase, muted: false, video: Video::Off, filter: Filter::current(), noise: NOISE.get(), screen: SCREEN.get() }
    }
}

pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Copy)]
pub enum Side {
    Peer,
    Own,
}

impl Side {
    fn slot(self) -> MutexGuard<'static, Option<Picture>> {
        FRAMES[self as usize].lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn post(self, picture: Option<Picture>) {
        if std::mem::replace(&mut *self.slot(), picture).is_none() {
            emit(Event::Picture(self));
        }
    }

    pub fn take(self) -> Option<Picture> {
        self.slot().take()
    }
}

#[derive(Clone)]
pub enum Act {
    Dial { peer: String, video: bool },
    Answer,
    Hangup,
    Mute,
    Video,
    Filter,
    Noise,
    Screen,
}
