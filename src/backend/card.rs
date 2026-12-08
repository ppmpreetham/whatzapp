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

#[cfg(test)]
mod tests {
    use super::*;

    const WHATSAPP: &str = "BEGIN:VCARD\nVERSION:3.0\nN:;Airair;;;\nFN:Airair\nTEL;type=CELL;waid=919812345678:+91 98123 45678\nEND:VCARD";

    #[test]
    fn reads_what_whatsapp_sends() {
        let cards = split(WHATSAPP);
        assert_eq!((cards[0].name.as_str(), cards[0].number.as_str()), ("Airair", "+91 98123 45678"));
    }

    #[test]
    fn only_a_whatsapp_number_can_be_messaged() {
        assert_eq!(split(WHATSAPP)[0].jid.as_deref(), Some("919812345678@s.whatsapp.net"));
        assert_eq!(split(&build("Bo", "+1 555 0100"))[0].jid.as_deref(), Some("15550100@s.whatsapp.net"));
        assert_eq!(split("BEGIN:VCARD
FN:Landline
TEL;type=HOME:+1 555
END:VCARD")[0].jid, None);
    }

    #[test]
    fn many_cards_and_their_title() {
        let text = [WHATSAPP, &build("Alla", "+44 7700 900123"), &build("Bo", "123")].join(SEP);
        let cards = split(&text);
        assert_eq!(cards.len(), 3);
        assert_eq!(title(&cards), "Airair and 2 other contacts");
        assert_eq!(title(&cards[..2]), "Airair and 1 other contact");
        assert_eq!(cards[1].number, "+447700900123");
    }

    #[test]
    fn a_photo_never_reaches_the_qr() {
        let vcard = format!("BEGIN:VCARD\nVERSION:3.0\nFN:Pic\nTEL:+1 555\nPHOTO;ENCODING=b;TYPE=JPEG:{}\n {}\nEND:VCARD", "A".repeat(500), "B".repeat(500));
        let scan = split(&vcard)[0].scan();
        assert!(scan.contains("FN:Pic") && scan.contains("END:VCARD") && !scan.contains("AAAA") && !scan.contains("BBBB"), "{scan}");
    }

    #[test]
    fn a_huge_card_falls_back_to_name_and_number() {
        let vcard = format!("BEGIN:VCARD\nVERSION:3.0\nFN:Big\nTEL:+1 555 0100\nNOTE:{}\nEND:VCARD", "x".repeat(3_000));
        let scan = split(&vcard)[0].scan();
        assert!(scan.len() < 200 && scan.contains("FN:Big") && scan.contains("waid=15550100"), "{scan}");
    }

    #[test]
    fn the_old_placeholder_is_not_a_card() {
        assert!(split("[Contact]").is_empty());
        assert!(split("").is_empty());
    }

    #[test]
    fn nameless_cards_use_the_number() {
        assert_eq!(split("BEGIN:VCARD\nTEL:+1 555\nEND:VCARD")[0].name, "+1 555");
        assert_eq!(split("BEGIN:VCARD\nEND:VCARD")[0].name, "Unknown");
    }
}
