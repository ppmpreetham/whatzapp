use crate::components::thread::{Chat, Chats};
use crate::utils;

#[derive(Clone, Copy, PartialEq, Eq, strum::Display)]
pub enum Tab {
    All,
    Unread,
    Groups,
    Archived,
    Locked,
    Tag(usize),
}

impl Tab {
    #[must_use]
    pub fn matches(self, chats: &Chats, chat: &Chat) -> bool {
        match self {
            Self::Locked => chat.locked(),
            _ => {
                !chat.locked()
                    && chat.archived() == (self == Self::Archived)
                    && match self {
                        Self::Unread => chat.unread > 0,
                        Self::Groups => utils::is_group(&chat.jid),
                        Self::Tag(at) => chats.labels.get(at).is_some_and(|(id, _)| chat.tags.contains(id)),
                        _ => true,
                    }
            }
        }
    }
}

pub fn tucked(chats: &Chats, tab: Tab) -> (usize, usize) {
    chats.list.iter().filter(|c| tab.matches(chats, c)).fold((0, 0), |(all, unread), c| (all + 1, unread + usize::from(c.unread > 0)))
}

pub fn unread(chats: &Chats) -> usize {
    chats.list.iter().filter(|c| Tab::Unread.matches(chats, c)).count()
}
