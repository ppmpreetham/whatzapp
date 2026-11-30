use super::event::Event;

#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub enum Session {
    #[default]
    Starting,
    Pairing(String),
    Online { offline: bool },
    Failed(String),
}

// state machine
impl Session {
    pub fn next(self, event: Event) -> Self {
        match (self, event) {
            (_, Event::Qr(code)) => Self::Pairing(code),
            (_, Event::Connected) => Self::Online { offline: false },
            (_, Event::LoggedOut) => Self::Starting,
            (Self::Starting, Event::Cached) => Self::Online { offline: false },
            (Self::Online { .. }, Event::Offline | Event::Failed(_)) => Self::Online { offline: true },
            (_, Event::Failed(reason)) => Self::Failed(reason),
            (session, _) => session,
        }
    }
}
