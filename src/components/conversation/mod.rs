mod attach;
mod composer;
mod emoji;
mod feed;
mod find;
mod header;
mod picker;
mod shortcode;

use blenderui::prelude::*;

use crate::backend::call::Call;
use crate::components::thread::Chats;
use crate::theme;
use composer::Composer;
use feed::Feed;
use crate::backend::quote::Quote;
use header::Header;

pub use emoji::Emoji;
pub use find::Find;
pub use shortcode::Shortcode;
pub use picker::{Pick, Picker};
use find::FindBar;

const ROUND: &str = "shrink-0 rounded-full flex items-center justify-center transition-[transform,background-color] duration-150 active:scale-95";

#[component]
pub fn Conversation(name: SharedString, avatar: SharedString, chat: usize, inbox: Signal<Chats>, shift: Signal<bool>, find: Find, view: Signal<Option<String>>, list: Shortcode, reply: Signal<Option<Quote>>, call: Signal<Option<Call>>) {
    rsx! {
        <div class="relative flex flex-col w-full h-full bg-[color:var(--wz-bg)] text-[color:var(--wz-fg)]" style={theme::vars()}>
            <Header name={name} avatar={avatar} find={find} inbox={inbox} chat={chat} call={call} />
            <FindBar find={find} inbox={inbox} chat={chat} />
            <Feed inbox={inbox} chat={chat} view={view} reply={reply} />
            <Composer inbox={inbox} chat={chat} shift={shift} list={list} reply={reply} />
        </div>
    }
}
