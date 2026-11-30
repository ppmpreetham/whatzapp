use crate::theme;

/// join classes
#[must_use]
pub fn cx(parts: &[&str]) -> String {
    parts.iter().copied().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ")
}

/// theme colors inlinning
#[must_use]
pub fn style(props: &[(&str, &str)]) -> String {
    props
        .iter()
        .map(|(prop, name)| format!("{prop}:{}", theme::color(name)))
        .collect::<Vec<_>>()
        .join(";")
}

/// initial or ?
#[must_use]
pub fn initial(name: &str) -> String {
    name.chars().next().map_or_else(|| '?'.to_string(), |c| c.to_uppercase().to_string())
}

/// the number or name before the server and device
#[must_use]
pub fn user(jid: &str) -> &str {
    jid.split(['@', ':']).next().unwrap_or_default()
}

const SHORTEST: usize = 6;

/// digits of every @number tag
#[must_use]
pub fn tags(text: &str) -> Vec<std::ops::Range<usize>> {
    let digits = |at: usize| text[at + 1..].bytes().take_while(u8::is_ascii_digit).count();
    text.match_indices('@').map(|(at, _)| at + 1..at + 1 + digits(at)).filter(|r| r.len() >= SHORTEST).collect()
}

/// text with the digits of its n-th tag swapped for the n-th number
#[must_use]
pub fn retag(text: &str, numbers: impl IntoIterator<Item = String>) -> String {
    let (mut out, mut at) = (String::with_capacity(text.len()), 0);
    for (r, number) in tags(text).into_iter().zip(numbers) {
        out.push_str(&text[at..r.start]);
        out.push_str(&number);
        at = r.end;
    }
    out.push_str(&text[at..]);
    out
}

#[cfg(test)]
mod tests {
    use super::{retag, tags};

    #[test]
    fn only_long_numbers_after_an_at_sign_are_tags() {
        assert_eq!(tags("hi @99 and @144014682681437 ok").len(), 1);
        assert_eq!(retag("yo @144014682681437 wya", ["919876543210".to_string()]), "yo @919876543210 nga wya");
    }
}
