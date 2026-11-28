mod composer;
mod feed;
mod find;
mod header;

use blenderui::prelude::*;

use crate::components::thread::Chats;
use crate::theme;
use composer::Composer;
use feed::Feed;
use header::Header;

pub use find::Find;
use find::FindBar;

const ROUND: &str = "shrink-0 rounded-full flex items-center justify-center transition-[transform,background-color] duration-150 active:scale-95";

#[component]
pub fn Conversation(name: SharedString, avatar: SharedString, chat: usize, inbox: Signal<Chats>, shift: Signal<bool>, find: Find) {
    rsx! {
        <div class="relative flex flex-col w-full h-full bg-[color:var(--wz-bg)] text-[color:var(--wz-fg)]" style={theme::vars()}>
            <Header name={name} avatar={avatar} find={find} />
            <div class="h-px shrink-0 bg-[color:var(--wz-border)]" />
            <FindBar find={find} inbox={inbox} chat={chat} />
            <Feed inbox={inbox} chat={chat} />
            <Composer inbox={inbox} chat={chat} shift={shift} />
        </div>
    }
}
