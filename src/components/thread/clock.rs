use std::sync::OnceLock;

fn offset() -> i64 {
    static LOCAL: OnceLock<i64> = OnceLock::new();
    *LOCAL.get_or_init(|| time::UtcOffset::current_local_offset().map_or(0, |o| i64::from(o.whole_seconds())))
}

fn render(ts: u32, offset: i64, buf: &mut [u8; 5]) -> &str {
    let minutes = (i64::from(ts) + offset).rem_euclid(86_400) / 60;
    let (hours, minutes) = (minutes / 60, minutes % 60);
    *buf = [b'0' + (hours / 10) as u8, b'0' + (hours % 10) as u8, b':', b'0' + (minutes / 10) as u8, b'0' + (minutes % 10) as u8];
    std::str::from_utf8(buf).unwrap_or_default()
}

const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

#[must_use]
pub fn label(ts: u64, now: u64) -> String {
    let zone = offset();
    let (day, today) = ((ts as i64 + zone).div_euclid(86_400), (now as i64 + zone).div_euclid(86_400));
    match today - day {
        ..=0 => hhmm(ts as u32, &mut [0; 5]).into(),
        1 => "Yesterday".into(),
        2..=6 => DAYS[(day + 4).rem_euclid(7) as usize].into(),
        _ => time::Date::from_julian_day(day as i32 + 2_440_588).map_or_else(|_| String::new(), |d| format!("{:02}/{:02}/{}", d.day(), u8::from(d.month()), d.year())),
    }
}

pub fn hhmm(ts: u32, buf: &mut [u8; 5]) -> &str {
    render(ts, offset(), buf)
}
