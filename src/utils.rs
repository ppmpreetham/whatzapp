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
