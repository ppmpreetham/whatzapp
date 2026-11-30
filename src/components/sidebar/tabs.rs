use crate::components::thread::{Chat, Chats};
use crate::utils;

#[derive(Clone, Copy, PartialEq, Eq, strum::Display)]
pub enum Tab {
    All,
    Unread,
    Groups,
    Archived,
}

impl Tab {
    #[must_use]
    pub fn matches(self, chat: &Chat) -> bool {
        chat.archived == (self == Self::Archived)
            && match self {
                Self::All | Self::Archived => true,
                Self::Unread => chat.unread > 0,
                Self::Groups => utils::is_group(&chat.jid),
            }
    }
}

pub fn archived(chats: &Chats) -> (usize, usize) {
    chats.list.iter().filter(|c| c.archived).fold((0, 0), |(all, unread), c| (all + 1, unread + usize::from(c.unread > 0)))
}

pub fn unread(chats: &Chats) -> usize {
    chats.list.iter().filter(|c| Tab::Unread.matches(c)).count()
}
