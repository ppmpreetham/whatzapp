use blenderui::prelude::*;
use blenderui::vlist::variable_list;
use crate::{keys, search, theme, utils};
use crate::components::conversation::Conversation;
use crate::backend::event::{self, Event};
use crate::backend::init;
use crate::components::thread::{avatar, loaded, older, pin, push, rename, sample, status, wanted, Chats};
use crate::components::burn::Burn;
use crate::components::sidebar::{self, syncing::Syncing, Sidebar};
use crate::pages::stepper::Stepper;
use crate::backend::session::Session;
use blenderui::motion::use_motion_value;
use blenderui::vars;
use blenderui::UiSender;

#[component]
pub fn App(ui: UiSender) {
    let session = use_signal(Session::default());
    let burn_code = use_signal(None::<String>);
    let sync = use_signal(None::<u32>);
    let query = use_signal(String::new());
    let shift = use_signal(false);
    let found = use_signal(None::<Sidebar>);
    let finder = ui.clone();
    let selected = use_signal(0usize);
    let inbox = use_signal(Chats::new(selected));
    let burst = use_motion_value(0.0);

    use_effect!(move || {
        if std::env::var_os("WZ_SAMPLE").is_some() {
            ui.send(move |cx| {
                inbox.update(|c| sample(c, cx, 40, 10_000_000));
                session.set(Session::Online { offline: false });
            });
            return;
        }
        let Some(mut events) = init::start() else { return };
        std::thread::spawn(move || {
            while let Some(first) = events.blocking_recv() {
                let batch: Vec<Event> = std::iter::once(first).chain(std::iter::from_fn(|| events.try_recv().ok())).collect();
                ui.send(move |cx| {
                    let mut messages = false;
                    for event in batch {
                        match event {
                            Event::Message { chat, name, row } => {
                                inbox.update(|c| push(c, cx, chat, name, row));
                                messages = true;
                            }
                            Event::Status { chat, id, state } => inbox.update(|c| status(c, cx, &chat, &id, state)),
                            Event::Avatar { chat, path } => inbox.update(|c| avatar(c, cx, &chat, path)),
                            Event::Name { chat, name } => inbox.update(|c| rename(c, cx, &chat, name)),
                            Event::Older { chat, rows } => inbox.update(|c| older(c, cx, &chat, &rows)),
                            Event::Backfilled(chat) => event::older(&chat, inbox.with(|c| loaded(c, cx, &chat))),
                            Event::Pin { chat, id, on } => inbox.update(|c| pin(c, cx, &chat, &id, on)),
                            Event::LoggedOut => {
                                inbox.set(Chats::new(selected));
                                selected.set(0);
                                query.set(String::new());
                                found.set(None);
                                sync.set(None);
                                burn_code.set(None);
                                session.set(Session::Starting);
                            }
                            Event::Sync(percent) => sync.set((percent < 100).then(|| percent.max(sync.get().unwrap_or(0)))),
                            event => {
                                if let (Session::Pairing(code), Event::Connected) = (session.get(), &event) {
                                    burn_code.set(Some(code));
                                }
                                session.update(|s| *s = std::mem::take(s).next(event));
                            }
                        }
                    }
                    if messages {
                        burst.set(0.0);
                        burst.animate(1.0, vars! { duration: 0.3, ease: "none" });
                    }
                });
            }
        });
    }, []);

    let (current, face, count, sidebar) = inbox.with(|c| {
        let chat = c.list.get(selected.get());
        (chat.map_or_else(String::new, |c| c.name.clone()), chat.map_or_else(SharedString::default, |c| c.avatar.clone()), c.list.len(), c.sidebar)
    });
    let find = move |text: String| {
        query.set(text.clone());
        finder.send(move |cx| found.set(inbox.with(|c| search::filter(c, cx, selected, &text))));
    };

    let stepper = |session: Session| rsx! {
      <body class="m-0 size-full" style={utils::style(&[("background-color", "background"), ("color", "foreground")])}>
        <Stepper session={session} />
      </body>
    };

    let burn = |code: Option<String>| match code {
        Some(code) => rsx! { <div class="absolute inset-0 z-20 pointer-events-none"><Burn data={SharedString::from(code)} done={burn_code} /></div> },
        None => rsx! { <div /> },
    };

    let offline_banner = |offline: bool| if offline {
        rsx! { <div class="absolute top-0 inset-x-0 z-30 py-1 text-center text-xs" style={utils::style(&[("background-color", "secondary.background"), ("color", "muted.foreground")])}>"Reconnecting..."</div> }
    } else {
        rsx! { <div /> }
    };

    let chats_view = |burn_code: Option<String>, offline: bool| rsx! {
      <body class="m-0 size-full flex flex-row relative" onKeyDownCapture={move |e, w, cx| keys::handle(e, w, cx, count, selected, shift)} style={utils::style(&[("background-color", "background"), ("color", "foreground")])}>
        <div class="w-96 shrink-0 flex flex-col overflow-hidden border-r" style={utils::style(&[("border-color", "border")])}>
          <div class="flex items-center justify-between px-4 py-3">
            <span class="text-lg font-semibold">"Chats"</span>
            <div class={format!("size-8 rounded-full flex items-center justify-center cursor-pointer hover:bg-[{}]", theme::color("secondary.active.background"))}>
              <img src="public/icons/search.svg" width="16" height="16" />
            </div>
          </div>
          {match sync.get() {
              Some(percent) => rsx! { <Syncing percent={percent} /> },
              None => rsx! { <div /> },
          }}
          <label class="ml-2 mr-[18px] mb-2 px-3 h-9 flex items-center gap-2 rounded-lg" style={utils::style(&[("background-color", "secondary.background")])}>
            <img src="public/icons/search.svg" width="16" height="16" />
            <textarea class="flex-1 min-w-0 bg-transparent border-none outline-none resize-none text-sm leading-5" style={utils::style(&[("color", "foreground")])} rows="1" live="true" placeholder="Search" value={query.get()} onInput={move |e| find(e.value.replace(['\n', '\t'], ""))} />
          </label>
          <div class="flex-1 min-h-0" onClick={move |_, w, _| w.focus_input("composer")}>
            {match found.get().or(sidebar) {
                Some(rows) => rsx! { {variable_list(&rows).on_item_click(move |i, list| sidebar::chat(list, i).into_iter().for_each(|at| selected.set(at))).on_item_hover(|item, list| sidebar::hover(list, item)).on_view_change(move |info| { let jids = inbox.update_untracked(|c| wanted(c, info.range.clone())); if !jids.is_empty() { event::avatars(jids); } }).size_full()} },
                None => rsx! { <div /> },
            }}
          </div>
        </div>
        <div class="flex-1 min-w-0">
          <Conversation name={current} avatar={face} chat={selected.get()} inbox={inbox} shift={shift} />
        </div>
        <div class="absolute top-0 left-0 pointer-events-none">{canvas(move |_, _| { let _ = burst.get(); }).w(px(1.0)).h(px(1.0))}</div>
        {offline_banner(offline)}
        {burn(burn_code)}
      </body>
    };

    rsx! {
        <div class="size-full">
            {match session.get() {
                Session::Online { offline } => chats_view(burn_code.get(), offline),
                other => stepper(other),
            }}
        </div>
    }
}
