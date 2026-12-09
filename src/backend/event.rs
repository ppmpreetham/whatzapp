use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use super::attachment::Attachment;
use super::call::{Act, Call, Side};
use super::card;
use super::kind::Kind;
use super::model::{Member, Row, State};
use super::quote::Quote;
use crate::update::Stage;

pub enum Event {
    Qr(String),
    Connected,
    Cached,
    LoggedOut,
    Offline,
    Failed(String),
    Message { chat: String, name: String, row: Row },
    Status { chat: String, id: String, state: State, at: u64 },
    Name { chat: String, name: String, saved: bool },
    Avatar { chat: String, path: String },
    Me(String),
    Image { chat: String, id: String, path: String },
    Reaction { chat: String, id: String, by: String, emoji: String },
    Tally { chat: String, id: String, counts: Vec<(String, u32)> },
    Chat { chat: String, unread: Option<u32>, archived: Option<bool>, pinned: Option<bool>, muted: Option<bool> },
    Unread(String),
    Pin { chat: String, id: String, on: bool },
    Sync(u32),
    Older { chat: String, rows: Vec<Row>, loaded: usize },
    Trim(String),
    Open(String, String),
    Backfilled(String),
    Picked(Attachment),
    Pack { id: String, ok: bool },
    Vote { chat: String, poll: String, voter: String, ts: u64, payload: Vec<u8>, iv: Vec<u8> },
    Votes { chat: String, id: String, votes: Vec<Vec<String>> },
    Font { file: String, ok: bool },
    Call(Option<Call>),
    Picture(Side),
    Edited { chat: String, id: String, text: String },
    Members { chat: String, roster: Vec<Member>, everyone: bool },
    Seen { chat: String, id: String, who: String },
    Deleted { chat: String, id: String, everyone: bool },
    Update(Stage),
    Vault,
    Locked { chat: String, on: bool },
    Label { id: String, name: String, deleted: bool },
    Tagged { label: String, chat: String, on: bool },
}

#[derive(Clone, Copy, Debug)]
pub enum Mark {
    Read(bool),
    Pin(bool),
    Archive(bool),
    Mute(bool),
    Lock(bool),
}

pub enum Outgoing {
    Text { chat: String, kind: Kind, text: String, id: String, quote: Option<Quote>, mentions: Vec<String> },
    Resend { chat: String, id: String },
    Poll { chat: String, name: String, options: Vec<String>, most: u32 },
    Cancel { chat: String, id: String },
    Reach { chat: String, id: String, loaded: usize },
    Older { chat: String, loaded: usize },
    Avatars(Vec<String>),
    Download { chat: String, id: String },
    React { chat: String, id: String, mine: bool, emoji: String },
    Vote { chat: String, id: String, picked: Vec<String> },
    File { chat: String, path: String, caption: String, id: String },
    Call(Act),
    Edit { chat: String, id: String, text: String },
    Members { chat: String, fresh: bool },
    Contacts,
    Mark { chat: String, mark: Mark },
    Label { name: String },
    Tag { chat: String, label: String, on: bool },
    Forward { chat: String, id: String, to: String },
    Delete { chat: String, id: String, everyone: bool },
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

pub fn fresh() -> String {
    format!("3EB0{:018X}", since_epoch().as_nanos())
}

pub fn since_epoch() -> std::time::Duration {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default()
}

pub fn send(chat: &str, text: &str, quote: Option<Quote>, mentions: Vec<String>) {
    post(chat, Kind::Text, text, quote, mentions);
}

pub fn share(chat: &str, vcards: &[String]) {
    if !vcards.is_empty() {
        post(chat, Kind::Contact, &vcards.join(card::SEP), None, Vec::new());
    }
}

fn post(chat: &str, kind: Kind, text: &str, quote: Option<Quote>, mentions: Vec<String>) {
    let id = fresh();
    let row = Row { kind, quote: quote.clone(), ..Row::sending(id.clone(), text.into()) };
    emit(Event::Message { chat: chat.into(), name: String::new(), row });
    queue(Outgoing::Text { chat: chat.into(), kind, text: text.into(), id, quote, mentions });
}

pub fn poll(chat: &str, name: &str, options: Vec<String>, most: u32) {
    queue(Outgoing::Poll { chat: chat.into(), name: name.into(), options, most });
}

pub fn cancel(chat: &str, id: &str) {
    queue(Outgoing::Cancel { chat: chat.into(), id: id.into() });
}

pub fn resend(chat: &str, id: &str) {
    queue(Outgoing::Resend { chat: chat.into(), id: id.into() });
}

pub fn reach(chat: &str, id: &str, loaded: usize) {
    queue(Outgoing::Reach { chat: chat.into(), id: id.into(), loaded });
}

pub fn open(jid: &str, name: &str) {
    emit(Event::Open(jid.into(), name.into()));
}

pub fn forward(chat: &str, id: &str, to: &str) {
    queue(Outgoing::Forward { chat: chat.into(), id: id.into(), to: to.into() });
}

pub fn members(chat: &str) {
    queue(Outgoing::Members { chat: chat.into(), fresh: false });
}

pub fn contacts() {
    queue(Outgoing::Contacts);
}

pub fn label(name: &str) {
    queue(Outgoing::Label { name: name.into() });
}

pub fn tag(chat: &str, label: &str, on: bool) {
    queue(Outgoing::Tag { chat: chat.into(), label: label.into(), on });
}

pub fn mark(chat: &str, mark: Mark) {
    queue(Outgoing::Mark { chat: chat.into(), mark });
}

pub fn roster(chat: &str) {
    queue(Outgoing::Members { chat: chat.into(), fresh: true });
}

pub fn edit(chat: &str, id: &str, text: &str) {
    queue(Outgoing::Edit { chat: chat.into(), id: id.into(), text: text.into() });
}

pub fn delete(chat: &str, id: &str, everyone: bool) {
    queue(Outgoing::Delete { chat: chat.into(), id: id.into(), everyone });
}

pub fn call(act: Act) {
    queue(Outgoing::Call(act));
}

pub fn older(chat: &str, loaded: usize) {
    queue(Outgoing::Older { chat: chat.into(), loaded });
}

pub fn read(chat: &str) {
    let mut event = Event::Chat { chat: chat.into(), unread: Some(0), archived: None, pinned: None, muted: None };
    crate::storage::messages::save(std::slice::from_mut(&mut event));
    emit(event);
}

pub fn react(chat: &str, id: &str, mine: bool, emoji: &str) {
    queue(Outgoing::React { chat: chat.into(), id: id.into(), mine, emoji: emoji.into() });
}

pub fn download(chat: &str, id: &str) {
    queue(Outgoing::Download { chat: chat.into(), id: id.into() });
}

pub fn file(chat: &str, path: &str, caption: &str) {
    let id = fresh();
    queue(Outgoing::File { chat: chat.into(), path: path.into(), caption: caption.into(), id });
}

pub fn vote(chat: &str, id: &str, picked: Vec<String>) {
    queue(Outgoing::Vote { chat: chat.into(), id: id.into(), picked });
}

pub fn avatars(chats: Vec<String>) {
    queue(Outgoing::Avatars(chats));
}

fn queue(out: Outgoing) {
    if let Some(outbox) = OUT.get() {
        outbox.send(out).ok();
    }
}

pub fn emit(event: Event) {
    if let Some(sink) = SINK.get() {
        sink.send(event).ok();
    }
}
