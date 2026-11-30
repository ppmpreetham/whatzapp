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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scanning_the_code_goes_online() {
        let s = Session::Starting.next(Event::Qr("a".into())).next(Event::Qr("b".into())).next(Event::Connected);
        assert_eq!(s, Session::Online { offline: false });
    }

    #[test]
    fn reconnecting_clears_the_offline_flag() {
        let s = Session::Online { offline: false }.next(Event::Offline).next(Event::Connected);
        assert_eq!(s, Session::Online { offline: false });
    }

    #[test]
    fn dropping_only_marks_an_online_session_offline() {
        assert_eq!(Session::Online { offline: false }.next(Event::Offline), Session::Online { offline: true });
        assert_eq!(Session::Starting.next(Event::Offline), Session::Starting);
        assert_eq!(Session::Pairing("a".into()).next(Event::Offline), Session::Pairing("a".into()));
    }

    #[test]
    fn cached_chats_open_quietly_and_survive_a_failed_connect() {
        let s = Session::Starting.next(Event::Cached);
        assert_eq!(s, Session::Online { offline: false });
        assert_eq!(s.next(Event::Failed("net".into())), Session::Online { offline: true });
    }

    #[test]
    fn a_logout_starts_over() {
        assert_eq!(Session::Online { offline: false }.next(Event::LoggedOut), Session::Starting);
    }

    #[test]
    fn a_failure_is_kept_until_something_else_happens() {
        let s = Session::Starting.next(Event::Failed("db".into()));
        assert_eq!(s, Session::Failed("db".into()));
        assert_eq!(s.next(Event::Qr("a".into())), Session::Pairing("a".into()));
    }
}
