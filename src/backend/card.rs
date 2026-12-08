pub const SEP: &str = "\u{1e}";
const LIMIT: usize = 220;
const BLOBS: [&str; 3] = ["PHOTO", "LOGO", "SOUND"];

pub struct Card {
    pub name: String,
    pub number: String,
    pub vcard: String,
    pub jid: Option<String>,
}

fn field<'a>(vcard: &'a str, key: &str) -> Option<&'a str> {
    let found = vcard.lines().find_map(|line| {
        let (head, value) = line.split_once(':')?;
        head.split(';').next().is_some_and(|k| k.eq_ignore_ascii_case(key)).then_some(value.trim())
    });
    found.filter(|value| !value.is_empty())
}

fn waid(vcard: &str) -> Option<&str> {
    let found = vcard.lines().find_map(|line| {
        let (head, _) = line.split_once(':')?;
        head.split(';').find_map(|param| param.get(..5).filter(|key| key.eq_ignore_ascii_case("waid=")).map(|_| &param[5..]))
    });
    found.filter(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()))
}

fn blob(line: &str) -> bool {
    BLOBS.iter().any(|key| line.get(..key.len()).is_some_and(|head| head.eq_ignore_ascii_case(key)))
}

impl Card {
    fn parse(vcard: &str) -> Self {
        let number = field(vcard, "TEL").unwrap_or_default();
        let name = field(vcard, "FN").or_else(|| Some(number).filter(|n| !n.is_empty())).unwrap_or("Unknown");
        Self { name: name.into(), number: number.into(), vcard: vcard.trim().into(), jid: waid(vcard).map(|id| format!("{id}@s.whatsapp.net")) }
    }

    pub fn scan(&self) -> String {
        let mut skipping = false;
        let lean: Vec<&str> = self
            .vcard
            .lines()
            .filter(|line| {
                if line.starts_with([' ', '\t']) {
                    return !skipping;
                }
                skipping = blob(line);
                !skipping
            })
            .collect();
        let lean = lean.join("\n");
        if lean.len() <= LIMIT { lean } else { build(&self.name, &self.number) }
    }
}

pub fn split(text: &str) -> Vec<Card> {
    text.split(SEP).filter(|vcard| vcard.lines().any(|line| line.trim().eq_ignore_ascii_case("BEGIN:VCARD"))).map(Card::parse).collect()
}

pub fn title(cards: &[Card]) -> String {
    match cards {
        [] => String::new(),
        [one] => one.name.clone(),
        [first, rest @ ..] => format!("{} and {} other contact{}", first.name, rest.len(), if rest.len() == 1 { "" } else { "s" }),
    }
}

pub fn build(name: &str, number: &str) -> String {
    let digits: String = number.chars().filter(char::is_ascii_digit).collect();
    format!("BEGIN:VCARD\nVERSION:3.0\nFN:{}\nTEL;type=CELL;waid={digits}:+{digits}\nEND:VCARD", name.replace(['\n', '\r'], " "))
}
