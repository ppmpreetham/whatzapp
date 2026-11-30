use whatsapp_rust::prelude::*;

use super::model::ME;

pub const SEP: &str = "\u{1f}";
const GROUP: &str = "\u{1e}";

#[derive(Clone, Default)]
pub struct Poll {
    pub options: Vec<String>,
    pub votes: Vec<Vec<String>>,
    pub secret: Vec<u8>,
    pub creator: String,
    pub most: u32,
}

impl Poll {
    pub fn mine(&self, option: usize) -> bool {
        self.votes.get(option).is_some_and(|v| v.iter().any(|x| x == ME))
    }
}

pub fn poll(m: &wa::Message) -> Option<(String, Poll)> {
    let base = m.get_base_message();
    let made = [&base.poll_creation_message, &base.poll_creation_message_v2, &base.poll_creation_message_v3, &base.poll_creation_message_v5, &base.poll_creation_message_v6].into_iter().find_map(|p| p.as_option())?;
    let context = base.message_context_info.as_option().or(m.message_context_info.as_option());
    let secret = context.and_then(|c| c.message_secret.as_deref()).or(made.enc_key.as_deref()).filter(|s| s.len() == 32).unwrap_or_default().to_vec();
    Some((made.name.clone().unwrap_or_default(), Poll { options: made.options.iter().filter_map(|o| o.option_name.clone()).collect(), secret, most: made.selectable_options_count.unwrap_or(1), ..Poll::default() }))
}

pub fn pack(votes: &[Vec<String>]) -> String {
    votes.iter().map(|v| v.join(SEP)).collect::<Vec<_>>().join(GROUP)
}

pub fn unpack(text: &str) -> Vec<Vec<String>> {
    if text.is_empty() {
        return Vec::new();
    }
    text.split(GROUP).map(|g| g.split(SEP).filter(|v| !v.is_empty()).map(str::to_owned).collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::{pack, unpack};

    #[test]
    fn votes_survive_being_packed() {
        let votes = vec![vec!["a@s".to_string(), "b@s".to_string()], vec![], vec!["me".to_string()]];
        assert_eq!(unpack(&pack(&votes)), votes);
        assert!(unpack("").is_empty());
    }
}
