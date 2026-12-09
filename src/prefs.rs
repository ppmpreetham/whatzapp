use std::num::NonZeroU32;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, PoisonError};

use ring::pbkdf2::{derive, verify, PBKDF2_HMAC_SHA256};
use ring::rand::{SecureRandom, SystemRandom};
use serde_json::{json, Map, Value};
use strum::{FromRepr, IntoStaticStr};

use crate::{storage, utils};

const UNKNOWN: u8 = u8::MAX;
const FILE: &str = "settings.json";
const SCHEMA: &str = "settings.schema.json";
static EMBED: AtomicU8 = AtomicU8::new(UNKNOWN);
static ACCEPT: AtomicU8 = AtomicU8::new(UNKNOWN);
static STORE: Mutex<Option<Map<String, Value>>> = Mutex::new(None);

fn lowered(kind: impl Into<&'static str>) -> String {
    kind.into().to_lowercase()
}

fn legacy() -> Map<String, Value> {
    let root = storage::root();
    let mut found = Map::new();
    for key in ALL.iter().map(|flag| flag.name).chain(["embed", "accept", "pack"]) {
        let path = root.join(key);
        if let Ok(text) = std::fs::read_to_string(&path) {
            let text = text.trim();
            found.insert(key.into(), if ALL.iter().any(|flag| flag.name == key) { json!(text != "0") } else { json!(text) });
            let _ = std::fs::remove_file(path);
        }
    }
    found
}

fn schema() -> Value {
    let mut properties = Map::new();
    properties.insert("$schema".into(), json!({ "type": "string" }));
    for flag in ALL {
        properties.insert(flag.name.into(), json!({ "type": "boolean", "title": flag.label, "description": flag.hint, "default": flag.default }));
    }
    let (embeds, accepts) = ([Embed::Side, Embed::Top].map(lowered), [Accept::Both, Accept::Tab, Accept::Enter].map(lowered));
    properties.insert("embed".into(), json!({ "title": "Preview style", "enum": embeds, "default": "side" }));
    properties.insert("accept".into(), json!({ "title": "Accept suggestions with", "enum": accepts, "default": "both" }));
    properties.insert("locked".into(), json!({ "title": "Locked chats", "type": "array", "items": { "type": "string" }, "default": [] }));
    properties.insert("code".into(), json!({ "title": "Locked chats passcode (salted hash)", "type": "string" }));
    properties.insert("pack".into(), json!({ "title": "Icon pack", "type": "string", "default": "" }));
    json!({ "$schema": "http://json-schema.org/draft-07/schema#", "title": "WhatZapp settings", "type": "object", "properties": properties, "additionalProperties": false })
}

fn persist(map: &Map<String, Value>) {
    let mut out = Map::from_iter([("$schema".to_string(), json!(SCHEMA))]);
    out.extend(map.iter().map(|(k, v)| (k.clone(), v.clone())));
    let root = storage::root();
    let _ = std::fs::write(root.join(SCHEMA), serde_json::to_string_pretty(&schema()).unwrap_or_default());
    let _ = std::fs::write(root.join(FILE), serde_json::to_string_pretty(&out).unwrap_or_default());
}

fn store<R>(f: impl FnOnce(&mut Map<String, Value>) -> R) -> R {
    let mut held = STORE.lock().unwrap_or_else(PoisonError::into_inner);
    let map = held.get_or_insert_with(|| {
        std::fs::read_to_string(storage::root().join(FILE)).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_else(|| {
            let migrated = legacy();
            persist(&migrated);
            migrated
        })
    });
    f(map)
}

fn put(key: &str, value: Value) {
    store(|map| {
        map.insert(key.into(), value);
        persist(map);
    });
}

pub fn is_locked(jid: &str) -> bool {
    store(|map| map.get("locked").and_then(Value::as_array).is_some_and(|all| all.iter().any(|j| j.as_str() == Some(jid))))
}

pub fn lock(jid: &str, on: bool) {
    store(|map| {
        if let Some(all) = map.entry("locked").or_insert_with(|| json!([])).as_array_mut() {
            all.retain(|j| j.as_str() != Some(jid));
            if on {
                all.push(json!(jid));
            }
        }
        persist(map);
    });
}

pub const MIN: usize = 4;
const ROUNDS: NonZeroU32 = NonZeroU32::new(100_000).unwrap();

fn stored() -> Option<String> {
    store(|map| map.get("code").and_then(Value::as_str).filter(|code| code.contains('$')).map(str::to_owned))
}

pub fn has_code() -> bool {
    stored().is_some()
}

pub fn set_code(code: &str) {
    let (mut salt, mut hash) = ([0u8; 16], [0u8; 32]);
    let _ = SystemRandom::new().fill(&mut salt);
    derive(PBKDF2_HMAC_SHA256, ROUNDS, &salt, code.as_bytes(), &mut hash);
    put("code", json!(format!("{}${}", utils::hex(&salt), utils::hex(&hash))));
}

pub fn check(typed: &str) -> bool {
    let found = stored();
    let Some((salt, hash)) = found.as_deref().and_then(|code| code.split_once('$')) else { return false };
    verify(PBKDF2_HMAC_SHA256, ROUNDS, &utils::unhex(salt), typed.as_bytes(), &utils::unhex(hash)).is_ok()
}

fn read(key: &str) -> Option<Value> {
    store(|map| map.get(key).cloned())
}

#[derive(Clone, Copy, PartialEq, Eq, FromRepr, IntoStaticStr)]
#[repr(u8)]
pub enum Embed {
    Side,
    Top,
}

pub struct Flag {
    name: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
    default: bool,
    parent: Option<&'static Self>,
    cell: AtomicU8,
}

impl Flag {
    const fn new(name: &'static str, label: &'static str, hint: &'static str, default: bool, parent: Option<&'static Self>) -> Self {
        Self { name, label, hint, default, parent, cell: AtomicU8::new(UNKNOWN) }
    }

    pub fn get(&self) -> bool {
        match self.cell.load(Ordering::Relaxed) {
            UNKNOWN => {
                let on = read(self.name).and_then(|v| v.as_bool()).unwrap_or(self.default);
                self.cell.store(u8::from(on), Ordering::Relaxed);
                on
            }
            value => value == 1,
        }
    }

    pub fn locked(&self) -> bool {
        self.parent.is_some_and(|parent| !parent.get())
    }

    pub fn flip(&self) {
        let on = !self.get();
        self.cell.store(u8::from(on), Ordering::Relaxed);
        put(self.name, json!(on));
    }
}

macro_rules! flags {
    ($($id:ident: $name:literal, $label:literal, $hint:literal, $default:literal, $parent:expr;)*) => {
        $(pub static $id: Flag = Flag::new($name, $label, $hint, $default, $parent);)*
        pub static ALL: &[&Flag] = &[$(&$id),*];
    };
}

flags! {
    MARKS: "marks", "Show formatting marks", "Keep the *, _, ~ and ` characters visible around styled text.", false, None;
    LINKS: "links", "Show link previews", "Show a card with a link's title and picture when its message has one.", true, None;
    OTHERS: "others", "Show previews for links I didn't send", "Also show cards for links other people sent you.", true, Some(&LINKS);
    PEOPLE: "people", "Show people beside group messages", "Put a small picture or initial beside each person's messages in group chats.", true, None;
    GLIDE: "glide", "Glide the hover highlight", "Slide one highlight from chat to chat instead of fading each one.", false, None;
    SENDER: "sender", "Show who sent a group's last message", "Put the sender's name before the preview in the chat list.", true, None;
}

pub fn embed() -> Embed {
    match EMBED.load(Ordering::Relaxed) {
        UNKNOWN => {
            let kind = if read("embed").is_some_and(|v| v == "top") { Embed::Top } else { Embed::Side };
            EMBED.store(kind as u8, Ordering::Relaxed);
            kind
        }
        value => Embed::from_repr(value).unwrap_or(Embed::Side),
    }
}

pub fn set_embed(kind: Embed) {
    EMBED.store(kind as u8, Ordering::Relaxed);
    put("embed", json!(lowered(kind)));
}

#[derive(Clone, Copy, PartialEq, Eq, FromRepr, IntoStaticStr)]
#[repr(u8)]
pub enum Accept {
    Both,
    Tab,
    Enter,
}

impl Accept {
    #[must_use]
    pub const fn tab(self) -> bool {
        !matches!(self, Self::Enter)
    }

    #[must_use]
    pub const fn enter(self) -> bool {
        !matches!(self, Self::Tab)
    }
}

pub fn accept() -> Accept {
    match ACCEPT.load(Ordering::Relaxed) {
        UNKNOWN => {
            let kind = match read("accept").as_ref().and_then(Value::as_str) {
                Some("tab") => Accept::Tab,
                Some("enter") => Accept::Enter,
                _ => Accept::Both,
            };
            ACCEPT.store(kind as u8, Ordering::Relaxed);
            kind
        }
        value => Accept::from_repr(value).unwrap_or(Accept::Both),
    }
}

pub fn set_accept(kind: Accept) {
    ACCEPT.store(kind as u8, Ordering::Relaxed);
    put("accept", json!(lowered(kind)));
}

pub fn pack() -> String {
    read("pack").and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
}

pub fn set_pack(id: &str) {
    put("pack", json!(id));
}
