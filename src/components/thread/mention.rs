use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::backend::model::ME;
use crate::utils;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
    Push,
    Chat,
    Saved,
}

static NAMES: Mutex<BTreeMap<String, (Rank, String)>> = Mutex::new(BTreeMap::new());

pub fn learn(jid: &str, name: &str, rank: Rank) {
    let user = utils::user(jid);
    if let (false, false, Ok(mut names)) = (user.is_empty() || name == user, name.is_empty(), NAMES.lock()) {
        let entry = names.entry(user.into()).or_insert_with(|| (rank, name.into()));
        if rank >= entry.0 {
            *entry = (rank, name.into());
        }
    }
}

pub fn name(jid: &str) -> String {
    let user = utils::user(jid);
    if user == ME {
        return "You".into();
    }
    NAMES.lock().ok().and_then(|n| n.get(user).map(|(_, name)| name.clone())).unwrap_or_else(|| user.into())
}

pub fn resolve(text: &str) -> (String, Vec<(usize, usize)>) {
    let names = NAMES.lock();
    let (mut out, mut marks, mut at) = (String::with_capacity(text.len()), Vec::new(), 0);
    for r in utils::tags(text) {
        out.push_str(&text[at..r.start - 1]);
        let (start, user) = (out.len(), &text[r.start..r.end]);
        out.push('@');
        out.push_str(names.as_ref().ok().and_then(|n| n.get(user)).map_or(user, |(_, name)| name.as_str()));
        marks.push((start, out.len()));
        at = r.end;
    }
    out.push_str(&text[at..]);
    (out, marks)
}

pub fn saved(jid: &str) -> bool {
    NAMES.lock().is_ok_and(|n| n.get(utils::user(jid)).is_some_and(|(rank, _)| *rank == Rank::Saved))
}
