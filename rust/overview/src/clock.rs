//! Times as they are said: the hour here, the day, how long.

const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
pub const MINUTE: i64 = 60_000;
pub const HOUR: i64 = 60 * MINUTE;
pub const DAY: i64 = 24 * HOUR;

/// This place's clock: how far it is from the universal one, ms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clock {
    pub ahead: i64,
}

/// Ms since 1970.
pub fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// The day of a count of days since 1970: its year, its month from 1, its day.
fn civil(days: i64) -> (i64, usize, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let of = z.rem_euclid(146_097);
    let year = (of - of / 1460 + of / 36_524 - of / 146_096) / 365;
    let day = of - (365 * year + year / 4 - year / 100);
    let m = (5 * day + 2) / 153;
    let month = if m < 10 { m + 3 } else { m - 9 };
    (year + era * 400 + i64::from(month <= 2), month as usize, day - (153 * m + 2) / 5 + 1)
}
fn days(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let of = y.rem_euclid(400);
    let d = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    y.div_euclid(400) * 146_097 + of * 365 + of / 4 - of / 100 + d - 719_468
}

/// "2026-12-23T05:16:38.809Z", ms since 1970.
pub fn stamp(text: &str) -> Option<i64> {
    let n = |a: usize, b: usize| text.get(a..b)?.parse::<i64>().ok();
    let date = days(n(0, 4)?, n(5, 7)?, n(8, 10)?) * DAY;
    let time = match (n(11, 13), n(14, 16)) {
        (Some(h), Some(m)) => h * HOUR + m * MINUTE + n(17, 19).unwrap_or(0) * 1000,
        _ => 0,
    };
    Some(date + time)
}

impl Clock {
    /// "07:31".
    pub fn hour(&self, at: i64) -> String {
        let m = (at + self.ahead).rem_euclid(DAY) / MINUTE;
        format!("{:02}:{:02}", m / 60, m % 60)
    }
    /// "Wed 23 Dec".
    pub fn day(&self, at: i64) -> String {
        let d = (at + self.ahead).div_euclid(DAY);
        let (_, month, day) = civil(d);
        format!("{} {day} {}", DAYS[(d + 3).rem_euclid(7) as usize], MONTHS[month - 1])
    }
    /// The start of the day `at` is in.
    pub fn midnight(&self, at: i64) -> i64 {
        (at + self.ahead).div_euclid(DAY) * DAY - self.ahead
    }
    /// The hour if it is today's, else the day.
    pub fn when(&self, at: i64, now: i64) -> String {
        if at >= self.midnight(now) { self.hour(at) } else { self.day(at) }
    }
}

/// How long, said by the minute: "3 min", "2 h 05", "4 days".
pub fn span(ms: i64) -> String {
    let m = ms.max(0) / MINUTE;
    match m {
        0 => "under a minute".into(),
        1..60 => format!("{m} min"),
        60..2880 => format!("{} h {:02}", m / 60, m % 60),
        _ => format!("{} days", m / 1440),
    }
}
/// How long something took: seconds under a minute.
pub fn took(ms: i64) -> String {
    if ms < MINUTE { format!("{} s", (ms.max(0) + 500) / 1000) } else { span(ms + MINUTE / 2) }
}
/// How long, to the second: "42 s", "6 min 05 s", "1 h 02 min 05 s".
pub fn counted(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    match s {
        0..60 => format!("{s} s"),
        60..3600 => format!("{} min {:02} s", s / 60, s % 60),
        _ => format!("{} h {:02} min {:02} s", s / 3600, s / 60 % 60, s % 60),
    }
}
/// How long a thing should take, as it is said, ms: to ten seconds, past ten minutes to the minute. What is drawn of it goes by the same.
pub fn near(ms: i64) -> i64 {
    let step = if ms < 10 * MINUTE { 10_000 } else { MINUTE };
    ((ms + step / 2) / step * step).max(10_000)
}
/// The same in words: "40 s", "1 min 40 s", "12 min".
pub fn nearly(ms: i64) -> String {
    let ms = near(ms);
    if ms % MINUTE == 0 { span(ms) } else { counted(ms) }
}
/// How long is left till then, by a guess: "~2 min left".
pub fn left(ms: i64) -> String {
    if ms < MINUTE / 2 { "any moment now".into() } else { format!("~{} left", span(ms + MINUTE / 2)) }
}
/// How long since, all of them passing to the next second together.
pub fn since(at: i64, now: i64) -> String {
    counted((now.div_euclid(1000) - at.div_euclid(1000)) * 1000)
}
pub fn ago(ms: i64) -> String {
    if ms < MINUTE { "just now".into() } else { format!("{} ago", span(ms)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_is_said_as_it_is_here() {
        let at = stamp("2026-12-23T05:16:38.809Z").unwrap_or(0);
        assert_eq!(at, 1_798_002_998_000);
        let here = Clock { ahead: HOUR };
        assert_eq!((here.hour(at).as_str(), here.day(at).as_str()), ("06:16", "Wed 23 Dec"));
        assert_eq!(here.when(at, at + DAY), "Wed 23 Dec");
        assert_eq!(here.when(at, at + HOUR), "06:16");
        // (Past midnight here, the day before there.)
        assert_eq!(here.day(stamp("2026-12-31T23:30:00Z").unwrap_or(0)), "Fri 1 Jan");
        assert_eq!(stamp("nothing"), None);
    }

    #[test]
    fn how_long_is_said_by_the_minute() {
        assert_eq!([span(30_000), span(3 * MINUTE), span(125 * MINUTE), span(4 * DAY)], ["under a minute", "3 min", "2 h 05", "4 days"]);
        assert_eq!([took(12_400), took(90_000)], ["12 s", "2 min"]);
        assert_eq!([counted(-5), counted(59_999), counted(365_000), counted(3_725_000)], ["0 s", "59 s", "6 min 05 s", "1 h 02 min 05 s"]);
        assert_eq!([nearly(3_000), nearly(97_000), nearly(118_000), nearly(12 * MINUTE + 29_000)], ["10 s", "1 min 40 s", "2 min", "12 min"]);
        assert_eq!([left(-9), left(30_000), left(100_000), left(64 * MINUTE)], ["any moment now", "~1 min left", "~2 min left", "~1 h 04 left"]);
        assert_eq!([since(1_900, 3_000), since(1_100, 3_000), since(1_100, 3_999)], ["2 s", "2 s", "2 s"]);
    }
}
