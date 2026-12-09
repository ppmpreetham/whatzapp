use std::sync::Arc;

use blenderui::{Image, UiSender};

use super::shell::alert;
use crate::backend::call::{Call, Phase, Side};
use crate::backend::event::{self, Event};
use crate::backend::init;
use crate::backend::session::Session;
use crate::components::sidebar::{filter, Tab};
use crate::components::thread::{arrive, crew, revise, Revision, ballots, avatar, bump, flags, launch, loaded, older, lock, name_label, pin, push, rename, rephrase, reorder, tag, status, tally, trim, wanted};
use crate::hub::Hub;

const BATCH: usize = 256;

pub fn start(ui: UiSender, hub: Hub) {
    let Some(mut events) = init::start() else { return };
    crate::update::check();
    ui.send(move |cx| {
        super::phone::watch(cx, hub);
        super::shell::start(cx, hub);
    });
    std::thread::spawn(move || {
        while let Some(first) = events.blocking_recv() {
            let batch: Vec<Event> = std::iter::once(first).chain(std::iter::from_fn(|| events.try_recv().ok())).take(BATCH).collect();
            let named = batch.iter().any(|event| matches!(event, Event::Name { .. }));
            let cards = batch.iter().any(|event| matches!(event, Event::Message { .. } | Event::Chat { .. } | Event::Label { .. } | Event::Tagged { .. } | Event::Locked { .. } | Event::Unread(_) | Event::Name { .. } | Event::Avatar { .. } | Event::Edited { .. } | Event::Deleted { .. }));
            ui.send(move |cx| {
                let messages = batch.into_iter().fold(false, |seen, event| apply(hub, cx, event) | seen);
                settle(hub, cx, (messages, cards, named));
            });
        }
    });
}

fn apply(hub: Hub, cx: &mut blenderui::App, event: Event) -> bool {
    let inbox = hub.inbox;
    match event {
        Event::Message { chat, name, row } => {
            inbox.update(|c| push(c, cx, chat, &name, row));
            return true;
        }
        Event::Status { chat, id, state, .. } => inbox.update(|c| status(c, cx, &chat, &id, state)),
        Event::Chat { chat, unread, archived, pinned, muted } => inbox.update(|c| flags(c, cx, &chat, unread, archived, pinned, muted)),
        Event::Unread(chat) => unread(hub, cx, &chat),
        Event::Me(path) => hub.me.set(path),
        Event::Votes { chat, id, votes } => inbox.update(|c| ballots(c, cx, &chat, &id, votes)),
        Event::Picked(file) => hub.upload.update(|files| files.push(file)),
        Event::Pack { id, ok } => crate::icons::finish(hub, cx, &id, ok),
        Event::Tally { chat, id, counts } => inbox.update(|c| tally(c, cx, &chat, &id, counts)),
        Event::Image { chat, id, path } => inbox.update(|c| arrive(c, cx, &chat, &id, path)),
        Event::Avatar { chat, path } => inbox.update(|c| avatar(c, cx, &chat, path)),
        Event::Label { id, name, deleted } => inbox.update(|c| name_label(c, &id, &name, deleted)),
        Event::Tagged { label, chat, on } => inbox.update(|c| tag(c, &label, &chat, on)),
        Event::Name { chat, name, saved } => inbox.update(|c| rename(c, cx, &chat, &name, saved)),
        Event::Older { chat, rows, loaded } => inbox.update(|c| older(c, cx, &chat, &rows, loaded)),
        Event::Trim(chat) => inbox.update(|c| trim(c, cx, &chat)),
        Event::Open(jid, name) => {
            let at = inbox.update_untracked(|c| launch(c, cx, jid, &name));
            hub.open(at);
        }
        Event::Backfilled(chat) => event::older(&chat, inbox.with(|c| loaded(c, cx, &chat))),
        Event::Pin { chat, id, on } => inbox.update(|c| pin(c, cx, &chat, &id, on)),
        Event::Picture(side) => {
            let image = side.take().and_then(|p| Image::from_rgba(p.width, p.height, &p.rgba)).map(Arc::new);
            hub.show(|screen| match side {
                Side::Peer => screen.peer = image,
                Side::Own => screen.own = image,
            });
        }
        Event::Call(call) => {
            if let Some(Call { phase: Phase::Incoming, peer, .. }) = &call {
                alert(&hub.name(peer), "Incoming call");
            }
            super::phone::sync(hub, cx, call.as_ref());
            if hub.busy.get() != call.is_some() {
                hub.busy.set(call.is_some());
            }
            hub.show(|screen| screen.call = call);
        }
        Event::Seen { .. } | Event::Vote { .. } | Event::Reaction { .. } => {}
        Event::Members { chat, roster, everyone } => inbox.update(|c| crew(c, &chat, roster, everyone)),
        Event::Edited { chat, id, text } => inbox.update(|c| revise(c, cx, &chat, &id, Revision::Edit(text))),
        Event::Deleted { chat, id, everyone } => inbox.update(|c| revise(c, cx, &chat, &id, if everyone { Revision::Revoke } else { Revision::Forget })),
        Event::Update(stage) => hub.update.set(stage),
        Event::Locked { chat, on } => inbox.update(|c| lock(c, &chat, on)),
        Event::Vault => {
            hub.query.set(String::new());
            hub.pick(Tab::Locked, cx);
        }
        Event::Font { file, ok } => crate::fonts::finish(hub, &file, ok),
        Event::LoggedOut => hub.reset(),
        Event::Sync(percent) => hub.sync.set((percent < 100).then(|| percent.max(hub.sync.get().unwrap_or(0)))),
        event => session(hub, event),
    }
    false
}

fn unread(hub: Hub, cx: &mut blenderui::App, chat: &str) {
    hub.inbox.update(|c| bump(c, cx, chat));
    hub.inbox.with(|c| c.list.iter().find(|c| c.jid == chat && !c.muted).map(|c| alert(&c.name, &if c.by.is_empty() { c.last.to_string() } else { format!("{}: {}", c.by, c.last) })));
    if hub.inbox.with(|c| c.list.get(hub.selected.get()).is_some_and(|c| c.jid == chat)) {
        event::read(chat);
    }
}

fn session(hub: Hub, event: Event) {
    if let (Session::Pairing(code), Event::Connected) = (hub.session.get(), &event) {
        hub.burn.set(Some(code));
    }
    hub.session.update(|s| *s = std::mem::take(s).next(event));
}

fn settle(hub: Hub, cx: &mut blenderui::App, (messages, cards, named): (bool, bool, bool)) {
    if messages {
        hub.inbox.update_untracked(|c| reorder(c, cx));
    }
    if named {
        hub.inbox.with(|c| rephrase(c, cx));
    }
    let jids = hub.inbox.update_untracked(wanted);
    if !jids.is_empty() {
        event::avatars(jids);
    }
    if cards {
        let view = hub.inbox.with(|c| filter(c, cx, hub.selected, &hub.query.get(), hub.tab.get(), hub.reusable(), true));
        if view.is_some() || hub.found.get().is_some() {
            hub.swap(view);
        }
    }
    if messages {
        hub.pulse();
    }
}
