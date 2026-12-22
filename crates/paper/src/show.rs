//! How amounts, times and dates read on paper and in sentences. The rules are in docs/money-policy.md, section 9.
use coord_core::types::{Cents, Milli, Ppm, Secs};

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// "$1,234.56", and "−$1,234.56" for a credit.
pub fn money(c: Cents) -> String {
    let whole = c.0.unsigned_abs();
    let sign = if c.0 < 0 { "−" } else { "" };
    format!("{sign}${}.{:02}", commas(whole / 100), whole % 100)
}

fn commas(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

/// A number stored as `n / 10^places`, with only the decimals it needs.
fn decimal(n: i64, places: usize) -> String {
    let unit = 10_u64.pow(u32::try_from(places).unwrap_or(0));
    let size = n.unsigned_abs();
    let sign = if n < 0 { "−" } else { "" };
    let rest = format!("{:0places$}", size % unit);
    let rest = rest.trim_end_matches('0');
    let dot = if rest.is_empty() { "" } else { "." };
    format!("{sign}{}{dot}{rest}", commas(size / unit))
}

/// "22.5"
pub fn qty(q: Milli) -> String {
    decimal(q.0, 3)
}

/// "8.875%"
pub fn rate(r: Ppm) -> String {
    format!("{}%", decimal(r.0, 4))
}

/// "7.5 h" when that is exact, otherwise "7 h 20 min", so an amount always matches the time beside it.
pub fn hours(t: Secs) -> String {
    if t.0 % 36 == 0 {
        return format!("{} h", decimal(t.0 / 36, 2));
    }
    let (h, m, s) = (t.0 / 3600, t.0 % 3600 / 60, t.0 % 60);
    let parts = [(h, "h"), (m, "min"), (s, "s")];
    parts.iter().filter(|(n, _)| *n > 0).map(|(n, unit)| format!("{n} {unit}")).collect::<Vec<_>>().join(" ")
}

fn parts(day: &str) -> Option<(&str, &'static str, u32)> {
    let mut p = day.splitn(3, '-');
    let (year, month, day) = (p.next()?, p.next()?.parse::<usize>().ok()?, p.next()?.parse().ok()?);
    Some((year, MONTHS.get(month.checked_sub(1)?)?, day))
}

/// "2026-12-22" as "December 22, 2026".
pub fn long_day(day: &str) -> String {
    parts(day).map_or_else(String::new, |(y, m, d)| format!("{m} {d}, {y}"))
}

/// "2026-12-22" as "December 22".
pub fn day(day: &str) -> String {
    parts(day).map_or_else(String::new, |(_, m, d)| format!("{m} {d}"))
}

/// "one", "two and three", "one, two and three".
pub fn join(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_read_the_way_the_policy_says() {
        assert_eq!(money(Cents(123_456)), "$1,234.56");
        assert_eq!(money(Cents(-123_456)), "−$1,234.56");
        assert_eq!(money(Cents(5)), "$0.05");
        assert_eq!(money(Cents(100_000_000_000)), "$1,000,000,000.00");
        assert_eq!([rate(Ppm(88_750)), rate(Ppm(88_125)), rate(Ppm(500_000))], ["8.875%", "8.8125%", "50%"]);
        assert_eq!([qty(Milli(22_500)), qty(Milli(4_000)), qty(Milli(1))], ["22.5", "4", "0.001"]);
    }

    #[test]
    fn hours_are_exact_or_spelled_out() {
        assert_eq!([hours(Secs(27_000)), hours(Secs(3600)), hours(Secs(26_400)), hours(Secs(900))], ["7.5 h", "1 h", "7 h 20 min", "0.25 h"]);
    }

    #[test]
    fn dates_and_lists() {
        assert_eq!((long_day("2026-12-02").as_str(), day("2026-01-31").as_str()), ("December 2, 2026", "January 31"));
        assert_eq!(join(&["a".into(), "b".into(), "c".into()]), "a, b and c");
    }
}
