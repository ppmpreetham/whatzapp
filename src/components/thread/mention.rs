use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::utils;

static NAMES: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
const SHORTEST: usize = 6;

pub fn learn(jid: &str, name: &str) {
    let user = utils::user(jid);
    if let (false, false, Ok(mut names)) = (user.is_empty(), name.is_empty(), NAMES.lock()) {
        names.insert(user.into(), name.into());
    }
}

pub fn resolve(text: &str) -> (String, Vec<(usize, usize)>) {
    let names = NAMES.lock();
    let (mut out, mut tags, mut rest) = (String::with_capacity(text.len()), Vec::new(), text);
    while let Some(at) = rest.find('@') {
        let digits = rest[at + 1..].chars().take_while(char::is_ascii_digit).count();
        out.push_str(&rest[..at]);
        if digits >= SHORTEST {
            let user = &rest[at + 1..at + 1 + digits];
            let start = out.len();
            out.push('@');
            out.push_str(names.as_ref().ok().and_then(|n| n.get(user)).map_or(user, String::as_str));
            tags.push((start, out.len()));
            rest = &rest[at + 1 + digits..];
        } else {
            out.push('@');
            rest = &rest[at + 1..];
        }
    }
    out.push_str(rest);
    (out, tags)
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
