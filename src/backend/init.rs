// for first qr, bro needs to login thru his phone

use std::time::Duration;
use tokio::runtime::Runtime;
use tokio::sync::mpsc::UnboundedReceiver;

use super::bot::{self, Exit};
use super::event::{self, emit, Outgoing, Event};
use crate::storage::{db, messages};

const MAX_WAIT: u64 = 30;

pub fn start() -> Option<UnboundedReceiver<Event>> {
    let (events, outbox) = event::channel()?;
    db::migrate();
    std::thread::spawn(move || {
        let mut cached = false;
        messages::replay().for_each(|event| {
            cached |= matches!(event, Event::Message { .. });
            emit(event);
        });
        if cached {
            emit(Event::Cached);
        }
        db::index();
        supervise(outbox);
    });
    Some(events)
}

fn supervise(mut outbox: UnboundedReceiver<Outgoing>) {
    let Ok(r) = Runtime::new() else {
        return emit(Event::Failed("no async runtime".into()));
    };
    let mut wait = 1;
    loop {
        match r.block_on(bot::run(&mut outbox)) {
            Exit::LoggedOut => {
                db::forget();
                emit(Event::LoggedOut);
                wait = 1;
            }
            // expo backoff
            Exit::Dropped => {
                emit(Event::Offline);
                std::thread::sleep(Duration::from_secs(wait));
                wait = (wait * 2).min(MAX_WAIT);
            }
            Exit::Failed(reason) => {
                emit(Event::Failed(reason));
                std::thread::sleep(Duration::from_secs(wait));
                wait = (wait * 2).min(MAX_WAIT);
            }
        }
    }
}
