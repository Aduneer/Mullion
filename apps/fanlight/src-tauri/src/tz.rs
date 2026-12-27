//! Time zones: "time in tokyo", "tokyo time", "3pm london in new york", "15:30 utc to pst",
//! "9am in sydney" (from here), "noon paris" (to here). Offline, from Windows' own time zones:
//! their cities as Windows lists them ("(UTC+09:00) Osaka, Sapporo, Tokyo"), a few well-known ones
//! it leaves out (New York is "Eastern Time"), and the common abbreviations. Daylight saving is
//! Windows' to work out, for the day asked about.

use crate::calc::Answer;
use crate::ffi::{from_wide, reg_machine_string};
use std::collections::HashMap;
use std::sync::OnceLock;

/// What was asked: a time (or now) somewhere, wanted somewhere else. A place left out is here.
#[derive(Debug, PartialEq)]
struct Ask<'a> {
    /// Hours and minutes, 24-hour; None for now.
    time: Option<(u16, u16)>,
    from: Option<&'a str>,
    to: Option<&'a str>,
}

/// Cities and names Windows' list doesn't have, by its zone's key.
const ALIASES: &[(&str, &str)] = &[
    ("utc", "UTC"),
    ("gmt", "UTC"),
    ("et", "Eastern Standard Time"),
    ("est", "Eastern Standard Time"),
    ("edt", "Eastern Standard Time"),
    ("new york", "Eastern Standard Time"),
    ("nyc", "Eastern Standard Time"),
    ("boston", "Eastern Standard Time"),
    ("washington", "Eastern Standard Time"),
    ("miami", "Eastern Standard Time"),
    ("atlanta", "Eastern Standard Time"),
    ("toronto", "Eastern Standard Time"),
    ("montreal", "Eastern Standard Time"),
    ("ct", "Central Standard Time"),
    ("cst", "Central Standard Time"),
    ("cdt", "Central Standard Time"),
    ("chicago", "Central Standard Time"),
    ("dallas", "Central Standard Time"),
    ("houston", "Central Standard Time"),
    ("austin", "Central Standard Time"),
    ("mt", "Mountain Standard Time"),
    ("mst", "Mountain Standard Time"),
    ("mdt", "Mountain Standard Time"),
    ("denver", "Mountain Standard Time"),
    ("phoenix", "US Mountain Standard Time"),
    ("pt", "Pacific Standard Time"),
    ("pst", "Pacific Standard Time"),
    ("pdt", "Pacific Standard Time"),
    ("los angeles", "Pacific Standard Time"),
    ("la", "Pacific Standard Time"),
    ("san francisco", "Pacific Standard Time"),
    ("sf", "Pacific Standard Time"),
    ("seattle", "Pacific Standard Time"),
    ("vancouver", "Pacific Standard Time"),
    ("las vegas", "Pacific Standard Time"),
    ("anchorage", "Alaskan Standard Time"),
    ("honolulu", "Hawaiian Standard Time"),
    ("bst", "GMT Standard Time"),
    ("cet", "W. Europe Standard Time"),
    ("cest", "W. Europe Standard Time"),
    ("zurich", "W. Europe Standard Time"),
    ("munich", "W. Europe Standard Time"),
    ("frankfurt", "W. Europe Standard Time"),
    ("hamburg", "W. Europe Standard Time"),
    ("milan", "W. Europe Standard Time"),
    ("barcelona", "Romance Standard Time"),
    ("eet", "GTB Standard Time"),
    ("dubai", "Arabian Standard Time"),
    ("ist", "India Standard Time"),
    ("delhi", "India Standard Time"),
    ("bangalore", "India Standard Time"),
    ("bengaluru", "India Standard Time"),
    ("shanghai", "China Standard Time"),
    ("shenzhen", "China Standard Time"),
    ("manila", "Singapore Standard Time"),
    ("jst", "Tokyo Standard Time"),
    ("kst", "Korea Standard Time"),
    ("aest", "AUS Eastern Standard Time"),
    ("tel aviv", "Israel Standard Time"),
    ("johannesburg", "South Africa Standard Time"),
    ("cape town", "South Africa Standard Time"),
    ("lagos", "W. Central Africa Standard Time"),
    ("sao paulo", "E. South America Standard Time"),
    ("são paulo", "E. South America Standard Time"),
    ("rio", "E. South America Standard Time"),
    ("rio de janeiro", "E. South America Standard Time"),
];

/// The time an `Ask` is about, worked out from Windows' time zones.
pub fn answer(text: &str) -> Option<Answer> {
    let lower = text.trim().to_lowercase();
    let ask = parse(&lower)?;
    let zones = zones();
    let find = |p: &str| zones.get(p).cloned();
    let from = match ask.from {
        Some(p) => Some(find(p)?),
        None => None,
    };
    let to = match ask.to {
        Some(p) => Some(find(p)?),
        None => None,
    };
    if from.is_none() && to.is_none() {
        return None;
    }
    let here = win::here()?;
    let now = win::utc_now();
    let zone = |z: &Option<Place>| z.as_ref().map_or(Some(here), |p| win::zone(&p.key));
    let (from_zone, to_zone) = (zone(&from)?, zone(&to)?);
    let name = |z: &Option<Place>| z.as_ref().map_or("here".to_string(), |p| format!("in {}", p.name));
    match ask.time {
        None => {
            let there = win::to_local(&to_zone, &now)?;
            let local = win::to_local(&here, &now)?;
            let ahead = minutes(&there) - minutes(&local);
            let day = day_word(days(&there) - days(&local)).unwrap_or_else(|| weekday(&there).to_string());
            let when = if ahead == 0 { "the same as here".to_string() } else { format!("{} {}", span(ahead.abs()), if ahead > 0 { "ahead" } else { "behind" }) };
            Some(Answer { value: win::format_time(&there), detail: format!("Time {}, {day}, {when}", name(&to)), color: None })
        }
        Some((h, m)) => {
            // That time on today's date where it's asked about.
            let mut start = win::to_local(&from_zone, &now)?;
            start.hour = h;
            start.minute = m;
            start.second = 0;
            start.ms = 0;
            let utc = win::to_utc(&from_zone, &start)?;
            let there = win::to_local(&to_zone, &utc)?;
            let shift = day_word(days(&there) - days(&start)).map(|d| format!(", {d}")).unwrap_or_default();
            Some(Answer {
                value: win::format_time(&there),
                detail: format!("{} {} is {} {}{shift}", win::format_time(&start), name(&from), win::format_time(&there), name(&to)),
                color: None,
            })
        }
    }
}

fn parse(t: &str) -> Option<Ask<'_>> {
    for prefix in ["what time is it in ", "what's the time in ", "what is the time in ", "current time in ", "the time in ", "time in ", "time at "] {
        if let Some(rest) = t.strip_prefix(prefix) {
            return Some(Ask { time: None, from: None, to: Some(place(rest)?) });
        }
    }
    for suffix in [" time now", " time"] {
        if let Some(rest) = t.strip_suffix(suffix) {
            return Some(Ask { time: None, from: None, to: Some(place(rest)?) });
        }
    }
    let (time, rest) = clock(t)?;
    let rest = rest.trim();
    for sep in ["in ", "to "] {
        if let Some(to) = rest.strip_prefix(sep) {
            return Some(Ask { time: Some(time), from: None, to: Some(place(to)?) });
        }
    }
    let split = [" in ", " to "].iter().filter_map(|sep| rest.rfind(sep).map(|i| (i, sep.len()))).max();
    match split {
        Some((i, n)) => Some(Ask { time: Some(time), from: Some(place(&rest[..i])?), to: Some(place(&rest[i + n..])?) }),
        None => Some(Ask { time: Some(time), from: Some(place(rest)?), to: None }),
    }
}

fn place(p: &str) -> Option<&str> {
    let p = p.trim().trim_end_matches('?').trim();
    (!p.is_empty()).then_some(p)
}

/// A time at the start of `t`: "3pm", "3:30 pm", "15:00", "noon", "midnight". A bare number isn't
/// one ("3 in tokyo" might be anything). The rest after it.
fn clock(t: &str) -> Option<((u16, u16), &str)> {
    for (word, at) in [("noon", (12, 0)), ("midnight", (0, 0))] {
        if let Some(rest) = t.strip_prefix(word) {
            if rest.is_empty() || rest.starts_with(' ') {
                return Some((at, rest));
            }
        }
    }
    let b = t.as_bytes();
    let mut i = 0;
    while i < b.len() && i < 2 && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 {
        return None;
    }
    let h: u16 = t[..i].parse().ok()?;
    let mut m = 0;
    let mut colon = false;
    if b.get(i) == Some(&b':') && b.len() >= i + 3 && b[i + 1].is_ascii_digit() && b[i + 2].is_ascii_digit() {
        m = t[i + 1..i + 3].parse().ok()?;
        colon = true;
        i += 3;
    }
    let after = t[i..].trim_start();
    let half = ["a.m.", "p.m.", "am", "pm"].iter().find(|s| after.starts_with(*s));
    let (h, rest) = match half {
        Some(s) => {
            let rest = &after[s.len()..];
            if !(1..=12).contains(&h) {
                return None;
            }
            (if s.starts_with('p') { h % 12 + 12 } else { h % 12 }, rest)
        }
        None if colon && h < 24 => (h, &t[i..]),
        None => return None,
    };
    if m >= 60 || !(rest.is_empty() || rest.starts_with(' ')) {
        return None;
    }
    Some(((h, m), rest))
}

/// A zone, as it was asked for.
#[derive(Clone, Debug)]
struct Place {
    key: String,
    /// The city as Windows writes it, or the name typed: "Tokyo", "New York", "UTC".
    name: String,
}

/// Every name for a zone, lowercased: its cities, its key without "Standard Time", the aliases.
fn zones() -> &'static HashMap<String, Place> {
    static ZONES: OnceLock<HashMap<String, Place>> = OnceLock::new();
    ZONES.get_or_init(|| {
        let mut all = HashMap::new();
        for key in win::keys() {
            let display = reg_machine_string(&format!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Time Zones\{key}"), "Display").unwrap_or_default();
            for city in cities(&display) {
                all.entry(city.to_lowercase()).or_insert(Place { key: key.clone(), name: city.to_string() });
            }
            let short = key.trim_end_matches(" Standard Time").to_string();
            all.entry(short.to_lowercase()).or_insert(Place { key: key.clone(), name: short });
        }
        for (alias, key) in ALIASES {
            let name = if alias.len() <= 4 { alias.to_uppercase() } else { title(alias) };
            all.insert(alias.to_string(), Place { key: key.to_string(), name });
        }
        all
    })
}

/// The cities in a zone's display name, "(UTC+09:00) Osaka, Sapporo, Tokyo".
fn cities(display: &str) -> Vec<&str> {
    let names = display.split_once(") ").map_or("", |(_, n)| n);
    names.split(',').map(str::trim).filter(|c| !c.is_empty() && !c.contains('(')).collect()
}

fn title(s: &str) -> String {
    s.split(' ').map(|w| {
        let mut c = w.chars();
        c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
    }).collect::<Vec<_>>().join(" ")
}

fn days(t: &win::Time) -> i64 {
    civil_days(t.year as i64, t.month as i64, t.day as i64)
}

fn minutes(t: &win::Time) -> i64 {
    days(t) * 1440 + t.hour as i64 * 60 + t.minute as i64
}

/// Days since 1970-01-01 (Howard Hinnant's algorithm).
fn civil_days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn weekday(t: &win::Time) -> &'static str {
    ["Thursday", "Friday", "Saturday", "Sunday", "Monday", "Tuesday", "Wednesday"][days(t).rem_euclid(7) as usize]
}

fn day_word(diff: i64) -> Option<String> {
    match diff {
        1 => Some("the next day".into()),
        -1 => Some("the day before".into()),
        0 => None,
        n => Some(format!("{n:+} days")),
    }
}

/// "8 hours", "5½ hours", "45 minutes", "1 hour".
fn span(min: i64) -> String {
    let (h, m) = (min / 60, min % 60);
    match (h, m) {
        (0, m) => format!("{m} minutes"),
        (1, 0) => "1 hour".into(),
        (h, 0) => format!("{h} hours"),
        (h, 30) => format!("{h}½ hours"),
        (h, 45) => format!("{h}¾ hours"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// Windows' time zones (kernel32 and advapi32), by hand as Fanlight's other bindings are.
mod win {
    #![allow(non_snake_case)]
    use super::from_wide;

    #[repr(C)]
    #[derive(Clone, Copy, Default, Debug, PartialEq)]
    pub struct Time {
        pub year: u16,
        pub month: u16,
        pub weekday: u16,
        pub day: u16,
        pub hour: u16,
        pub minute: u16,
        pub second: u16,
        pub ms: u16,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Zone {
        bias: i32,
        standard_name: [u16; 32],
        standard_date: Time,
        standard_bias: i32,
        daylight_name: [u16; 32],
        daylight_date: Time,
        daylight_bias: i32,
        key: [u16; 128],
        dynamic_daylight_time_disabled: u8,
    }

    impl Default for Zone {
        fn default() -> Self {
            Zone {
                bias: 0,
                standard_name: [0; 32],
                standard_date: Time::default(),
                standard_bias: 0,
                daylight_name: [0; 32],
                daylight_date: Time::default(),
                daylight_bias: 0,
                key: [0; 128],
                dynamic_daylight_time_disabled: 0,
            }
        }
    }

    #[link(name = "advapi32", kind = "raw-dylib")]
    extern "system" {
        fn EnumDynamicTimeZoneInformation(index: u32, zone: *mut Zone) -> u32;
    }

    #[link(name = "kernel32", kind = "raw-dylib")]
    extern "system" {
        fn GetDynamicTimeZoneInformation(zone: *mut Zone) -> u32;
        fn SystemTimeToTzSpecificLocalTimeEx(zone: *const Zone, utc: *const Time, local: *mut Time) -> i32;
        fn TzSpecificLocalTimeToSystemTimeEx(zone: *const Zone, local: *const Time, utc: *mut Time) -> i32;
        fn GetSystemTime(now: *mut Time);
        fn GetTimeFormatEx(locale: *const u16, flags: u32, time: *const Time, format: *const u16, out: *mut u16, len: i32) -> i32;
    }

    const TIME_NOSECONDS: u32 = 0x2;
    const INVALID: u32 = 0xFFFF_FFFF;

    /// Every time zone's key, as Windows names them ("Tokyo Standard Time").
    pub fn keys() -> Vec<String> {
        let mut out = Vec::new();
        for i in 0.. {
            let mut z = Zone::default();
            if unsafe { EnumDynamicTimeZoneInformation(i, &mut z) } != 0 {
                break;
            }
            out.push(from_wide(&z.key));
        }
        out
    }

    /// The zone with this key.
    pub fn zone(key: &str) -> Option<Zone> {
        let want = key.to_lowercase();
        for i in 0.. {
            let mut z = Zone::default();
            if unsafe { EnumDynamicTimeZoneInformation(i, &mut z) } != 0 {
                return None;
            }
            if from_wide(&z.key).to_lowercase() == want {
                return Some(z);
            }
        }
        None
    }

    /// This PC's own time zone.
    pub fn here() -> Option<Zone> {
        let mut z = Zone::default();
        (unsafe { GetDynamicTimeZoneInformation(&mut z) } != INVALID).then_some(z)
    }

    pub fn utc_now() -> Time {
        let mut t = Time::default();
        unsafe { GetSystemTime(&mut t) };
        t
    }

    pub fn to_local(zone: &Zone, utc: &Time) -> Option<Time> {
        let mut t = Time::default();
        (unsafe { SystemTimeToTzSpecificLocalTimeEx(zone, utc, &mut t) } != 0).then_some(t)
    }

    pub fn to_utc(zone: &Zone, local: &Time) -> Option<Time> {
        let mut t = Time::default();
        (unsafe { TzSpecificLocalTimeToSystemTimeEx(zone, local, &mut t) } != 0).then_some(t)
    }

    /// A time as Windows writes it for you: "3:00 PM", or "15:00".
    pub fn format_time(t: &Time) -> String {
        let mut buf = [0u16; 64];
        let n = unsafe { GetTimeFormatEx(std::ptr::null(), TIME_NOSECONDS, t, std::ptr::null(), buf.as_mut_ptr(), buf.len() as i32) };
        if n <= 0 {
            return format!("{:02}:{:02}", t.hour, t.minute);
        }
        from_wide(&buf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_are_read() {
        let now = |to| Some(Ask { time: None, from: None, to: Some(to) });
        assert_eq!(parse("time in tokyo"), now("tokyo"));
        assert_eq!(parse("what time is it in new york?"), now("new york"));
        assert_eq!(parse("tokyo time"), now("tokyo"));
        assert_eq!(parse("3pm london in new york"), Some(Ask { time: Some((15, 0)), from: Some("london"), to: Some("new york") }));
        assert_eq!(parse("15:30 utc to pst"), Some(Ask { time: Some((15, 30)), from: Some("utc"), to: Some("pst") }));
        assert_eq!(parse("9am in sydney"), Some(Ask { time: Some((9, 0)), from: None, to: Some("sydney") }));
        assert_eq!(parse("noon paris"), Some(Ask { time: Some((12, 0)), from: Some("paris"), to: None }));
        assert_eq!(parse("12am tokyo"), Some(Ask { time: Some((0, 0)), from: Some("tokyo"), to: None }));
        assert_eq!(parse("12:15 p.m. berlin to tokyo"), Some(Ask { time: Some((12, 15)), from: Some("berlin"), to: Some("tokyo") }));
    }

    #[test]
    fn other_things_are_not_asks() {
        for t in ["3 in tokyo", "10 km in mi", "3pm", "13pm tokyo", "25:00 utc", "3:7pm utc", "notepad", "3pmx tokyo"] {
            assert_eq!(parse(t), None, "{t}");
        }
    }

    #[test]
    fn windows_lists_its_cities() {
        assert_eq!(cities("(UTC+09:00) Osaka, Sapporo, Tokyo"), ["Osaka", "Sapporo", "Tokyo"]);
        assert_eq!(cities("(UTC) Coordinated Universal Time"), ["Coordinated Universal Time"]);
        assert_eq!(cities("(UTC-05:00) Eastern Time (US & Canada)"), Vec::<&str>::new());
    }

    #[test]
    fn days_and_spans() {
        assert_eq!(civil_days(1970, 1, 1), 0);
        assert_eq!(civil_days(2026, 12, 2) - civil_days(2026, 11, 30), 2);
        assert_eq!(weekday(&win::Time { year: 2026, month: 12, day: 2, ..Default::default() }), "Wednesday");
        assert_eq!(span(480), "8 hours");
        assert_eq!(span(330), "5½ hours");
        assert_eq!(span(45), "45 minutes");
        assert_eq!(span(60), "1 hour");
    }

    /// On this PC: Windows' own zones answer.
    #[test]
    fn windows_answers() {
        let a = answer("12:00 utc to tokyo").expect("an answer");
        assert!(a.detail.contains("in UTC") && a.detail.contains("in Tokyo"), "{}", a.detail);
        assert!(a.value.contains('9') || a.value.contains("21"), "{}", a.value);
        assert!(answer("time in new york").is_some());
        assert!(answer("3pm atlantis to tokyo").is_none());
    }
}
