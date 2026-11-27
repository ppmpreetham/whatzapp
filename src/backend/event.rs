use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

pub enum Event {
    Qr(String),
    Connected,
    LoggedOut,
    Offline,
    Failed(String),
    Message { chat: String, name: String, mine: bool, text: String, id: String },
    Pin { chat: String, id: String, on: bool },
}

pub struct Outgoing {
    pub chat: String,
    pub text: String,
    pub id: String,
}

static SINK: OnceLock<UnboundedSender<Event>> = OnceLock::new();
static OUT: OnceLock<UnboundedSender<Outgoing>> = OnceLock::new();

pub fn channel() -> Option<(UnboundedReceiver<Event>, UnboundedReceiver<Outgoing>)> {
    let (sink, events) = unbounded_channel();
    let (out, outbox) = unbounded_channel();
    SINK.set(sink).ok()?;
    OUT.set(out).ok()?;
    Some((events, outbox))
}

pub fn send(chat: &str, text: &str) {
    let id = format!("3EB0{:018X}", SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
    emit(Event::Message { chat: chat.into(), name: String::new(), mine: true, text: text.into(), id: id.clone() });
    if let Some(out) = OUT.get() {
        out.send(Outgoing { chat: chat.into(), text: text.into(), id }).ok();
    }
}

pub fn emit(event: Event) {
    if let Some(sink) = SINK.get() {
        sink.send(event).ok();
    }
}
