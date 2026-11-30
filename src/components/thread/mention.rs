use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::backend::model::ME;
use crate::utils;

static NAMES: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

pub fn learn(jid: &str, name: &str) {
    let user = utils::user(jid);
    if let (false, false, Ok(mut names)) = (user.is_empty(), name.is_empty(), NAMES.lock()) {
        names.insert(user.into(), name.into());
    }
}

pub fn name(jid: &str) -> String {
    let user = utils::user(jid);
    if user == ME {
        return "You".into();
    }
    NAMES.lock().ok().and_then(|n| n.get(user).cloned()).unwrap_or_else(|| user.into())
}

pub fn resolve(text: &str) -> (String, Vec<(usize, usize)>) {
    let names = NAMES.lock();
    let (mut out, mut marks, mut at) = (String::with_capacity(text.len()), Vec::new(), 0);
    for r in utils::tags(text) {
        out.push_str(&text[at..r.start - 1]);
        let (start, user) = (out.len(), &text[r.start..r.end]);
        out.push('@');
        out.push_str(names.as_ref().ok().and_then(|n| n.get(user)).map_or(user, String::as_str));
        marks.push((start, out.len()));
        at = r.end;
    }
    out.push_str(&text[at..]);
    (out, marks)
}

#[cfg(test)]
mod tests {
    use super::{learn, resolve};

    #[test]
    fn a_number_tag_becomes_the_name_it_was_learned_with() {
        learn("144014682681437@lid", "Ram");
        let (text, tags) = resolve("hi @144014682681437 and @99 ok");
        assert_eq!(text, "hi @Ram and @99 ok");
        assert_eq!(tags, [(3, 7)]);
    }
}
