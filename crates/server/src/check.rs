//! Checks for values that arrive from outside. Used once, where the request comes in.
use crate::error::{Fail, Res};
use coord_core::money::{Cents, MAX_CENTS, MAX_MILLI, MAX_PPM, MAX_SECS, Milli, Ppm, Secs};
use coord_core::types::{Day, Id};

/// A required short text, trimmed.
pub fn name(field: &'static str, s: &str) -> Res<String> {
    let s = s.trim();
    if s.is_empty() {
        return Err(Fail::field(field, "This needs a name."));
    }
    text(field, s, 200)
}

/// Optional text, trimmed, up to `max` characters.
pub fn text(field: &'static str, s: &str, max: usize) -> Res<String> {
    let s = s.trim();
    if s.chars().count() > max {
        return Err(Fail::field(field, format!("Keep this under {max} characters.")));
    }
    Ok(s.to_owned())
}

/// `""` clears the date.
pub fn day(field: &'static str, s: &str) -> Res<Option<Day>> {
    if s.is_empty() {
        return Ok(None);
    }
    // A year like 0206 is a slip of the finger, and everything measured against it would be wrong.
    let day = s.parse::<jiff::civil::Date>().ok().filter(|d| (1900..=2200).contains(&d.year()));
    day.map(|d| Some(d.to_string())).ok_or_else(|| Fail::field(field, "That date doesn't look right."))
}

/// `""` clears the link.
pub fn id(s: &str) -> Option<Id> {
    (!s.is_empty()).then(|| s.to_owned())
}

pub fn color(field: &'static str, s: &str) -> Res<String> {
    let ok = s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit());
    if ok { Ok(s.to_lowercase()) } else { Err(Fail::field(field, "Pick a color.")) }
}

fn range(field: &'static str, n: i64, max: i64) -> Res<i64> {
    if (0..=max).contains(&n) { Ok(n) } else { Err(Fail::field(field, "That number is out of range.")) }
}
pub fn cents(field: &'static str, v: Cents) -> Res<i64> {
    range(field, v.0, MAX_CENTS)
}
pub fn ppm(field: &'static str, v: Ppm) -> Res<i64> {
    range(field, v.0, MAX_PPM)
}
pub fn milli(field: &'static str, v: Milli) -> Res<i64> {
    range(field, v.0, MAX_MILLI)
}
pub fn secs(field: &'static str, v: Secs) -> Res<i64> {
    range(field, v.0, MAX_SECS)
}
pub fn count(field: &'static str, v: u32) -> Res<u32> {
    if (1..=100_000).contains(&v) { Ok(v) } else { Err(Fail::field(field, "Use a whole number of 1 or more.")) }
}
