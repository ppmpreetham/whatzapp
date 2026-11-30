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

#[cfg(test)]
mod tests {
    use super::render;

    #[test]
    fn it_shows_the_time_of_day_in_the_given_offset() {
        let mut buf = [0; 5];
        assert_eq!(render(5 * 3600 + 7 * 60, 0, &mut buf), "05:07");
        assert_eq!(render(0, 19_800, &mut buf), "05:30");
        assert_eq!(render(0, -3600, &mut buf), "23:00");
    }
}
