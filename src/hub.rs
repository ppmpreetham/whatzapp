use std::collections::HashMap;
use std::sync::Arc;

use blenderui::motion::{use_motion_value, MotionValue};
use blenderui::prelude::*;
use blenderui::shell::Tray;
use blenderui::{vars, Image, WindowId};

use crate::backend::attachment::Attachment;
use crate::backend::event::{self, emit, Event, Mark};
use crate::backend::call::Call;
use crate::backend::quote::Quote;
use crate::backend::session::Session;
use crate::components::conversation::{Find, Shortcode};
use crate::components::roster::Crew;
use crate::components::sidebar::Point;
use crate::components::sidebar::{filter, Sidebar, Tab};
use crate::components::thread::{flags, Chats};
use crate::backend::model::Flags;
use crate::fonts::{self, Phase};
use crate::icons;
use crate::prefs::{self, Embed};
use crate::update::Stage;

#[derive(Clone, Default)]
pub struct Screen {
    pub call: Option<Call>,
    pub peer: Option<Arc<Image>>,
    pub own: Option<Arc<Image>>,
}

#[derive(Clone, Copy)]
pub struct Hub {
    pub session: Signal<Session>,
    pub burn: Signal<Option<String>>,
    pub sync: Signal<Option<u32>>,
    pub me: Signal<String>,
    pub query: Signal<String>,
    pub tab: Signal<Tab>,
    pub found: Signal<Option<Sidebar>>,
    spare: Signal<Option<Sidebar>>,
    pub selected: Signal<usize>,
    pub inbox: Signal<Chats>,
    pub find: Find,
    pub shortcode: Shortcode,
    pub shift: Signal<bool>,
    pub burst: MotionValue,
    pub settings: Signal<bool>,
    pub view: Signal<Option<String>>,
    pub upload: Signal<Vec<Attachment>>,
    pub reply: Signal<Option<Quote>>,
    pub edit: Signal<Option<(String, String)>>,
    pub forward: Signal<Option<(String, String)>>,
    pub poll: Signal<bool>,
    pub roster: Crew,
    pub code: Signal<Option<String>>,
    pub tags: Signal<bool>,
    pub draft: Signal<String>,
    pub menu: Signal<Option<Point>>,
    pub busy: Signal<bool>,
    pub tray: Signal<Option<Tray>>,
    pub screen: Signal<Option<Signal<Screen>>>,
    pub ring: Signal<Option<WindowId>>,
    pub embed: Signal<Embed>,
    pub prefs: Signal<u32>,
    pub fonts: Signal<HashMap<String, Phase>>,
    pub icons: Signal<HashMap<String, Phase>>,
    pub pack: Signal<String>,
    pub update: Signal<Stage>,
}

impl Hub {
    pub fn pulse(self) {
        self.burst.set(0.0);
        self.burst.animate(1.0, vars! { duration: 0.3, ease: "none" });
    }

    pub fn show(self, edit: impl FnOnce(&mut Screen)) {
        if let Some(screen) = self.screen.get() {
            screen.update(edit);
        }
    }

    #[must_use]
    pub fn name(self, jid: &str) -> String {
        self.inbox.with(|c| c.list.iter().find(|c| c.jid == jid).map(|c| c.name.clone())).unwrap_or_else(|| crate::utils::user(jid).into())
    }

    pub fn create() -> Self {
        let selected = use_signal(0usize);
        Self {
            session: use_signal(Session::default()),
            burn: use_signal(None),
            sync: use_signal(None),
            me: use_signal(String::new()),
            query: use_signal(String::new()),
            tab: use_signal(Tab::All),
            found: use_signal(None),
            spare: use_signal(None),
            selected,
            inbox: use_signal(Chats::new(selected)),
            find: Find::create(),
            shortcode: Shortcode::create(),
            shift: use_signal(false),
            burst: use_motion_value(0.0),
            settings: use_signal(false),
            view: use_signal(None),
            upload: use_signal(Vec::new()),
            reply: use_signal(None),
            edit: use_signal(None),
            forward: use_signal(None),
            poll: use_signal(false),
            roster: Crew::create(),
            code: use_signal(None),
            tags: use_signal(false),
            draft: use_signal(String::new()),
            menu: use_signal(None),
            busy: use_signal(false),
            tray: use_signal(None),
            screen: use_signal(None),
            ring: use_signal(None),
            embed: use_signal(prefs::embed()),
            prefs: use_signal(0),
            fonts: use_signal(fonts::phases()),
            icons: use_signal(icons::phases()),
            pack: use_signal(icons::chosen()),
            update: use_signal(Stage::default()),
        }
    }

    #[must_use]
    pub fn jid(self) -> Option<String> {
        self.inbox.with(|c| c.jid(self.selected.get()))
    }

    pub fn open(self, at: usize) {
        if self.tab.get() != Tab::Locked && self.inbox.with(|c| c.locked(at)) {
            return;
        }
        let from = self.selected.get();
        if at != from {
            self.jid().into_iter().for_each(|jid| emit(Event::Trim(jid)));
            let kept = self.inbox.update_untracked(|c| {
                let next = c.list.get_mut(at).map(|chat| std::mem::take(&mut chat.draft)).unwrap_or_default();
                c.list.get_mut(from).into_iter().for_each(|chat| chat.draft = self.draft.get());
                next
            });
            self.draft.set(kept);
        }
        self.selected.set(at);
    }

    pub fn shown(self) -> Option<Sidebar> {
        self.found.get().or_else(|| self.inbox.with(|c| c.sidebar))
    }

    pub fn swap(self, view: Option<Sidebar>) {
        if let Some(old) = self.found.get().filter(|_| view.is_none()) {
            self.spare.set(Some(old));
        }
        self.found.set(view);
    }

    pub fn reusable(self) -> Option<Sidebar> {
        self.found.get().or_else(|| self.spare.get())
    }

    pub fn lock(self, jid: &str, on: bool, cx: &mut blenderui::App) {
        let (now, mask) = Flags::LOCKED.pair(on);
        self.inbox.update(|c| flags(c, cx, jid, None, now, mask));
        event::mark(jid, Mark::Lock(on));
        self.pick(self.tab.get(), cx);
    }

    pub fn toggle(self, jid: &str, cx: &mut blenderui::App) {
        if self.inbox.with(|c| c.list.iter().any(|c| c.jid == jid && c.locked())) {
            self.lock(jid, false, cx);
        } else {
            self.code.set(Some(jid.into()));
        }
    }

    pub fn pick(self, tab: Tab, cx: &mut blenderui::App) {
        self.tab.set(tab);
        let hidden = self.inbox.with(|c| c.locked(self.selected.get()));
        if let (true, true, Some(next)) = (hidden, tab != Tab::Locked, self.inbox.with(|c| c.list.iter().position(|c| !c.locked()))) {
            self.open(next);
        }
        let view = self.inbox.with(|c| filter(c, cx, self.selected, &self.query.get(), tab, self.reusable(), false));
        self.swap(view);
    }

    pub fn ask(self, text: &str, cx: &mut blenderui::App) {
        let typed = text.trim().to_owned();
        if typed.len() >= prefs::MIN && prefs::has_code() {
            std::thread::spawn(move || if prefs::check(&typed) { emit(Event::Vault) });
        }
        self.query.set(text.into());
        let view = self.inbox.with(|c| filter(c, cx, self.selected, text, self.tab.get(), self.reusable(), false));
        self.swap(view);
    }

    pub fn reset(self) {
        self.inbox.set(Chats::new(self.selected));
        self.selected.set(0);
        self.query.set(String::new());
        self.found.set(None);
        self.sync.set(None);
        self.me.set(String::new());
        self.burn.set(None);
        self.busy.set(false);
        self.draft.set(String::new());
        self.session.set(Session::Starting);
    }
}
