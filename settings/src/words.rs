//! Numbers and dates as a person reads them.

/// As a shop says it: 1 GB is a billion bytes.
pub fn bytes(n: u64) -> String {
    match n {
        0..1_000 => format!("{n} B"),
        1_000..1_000_000 => format!("{} KB", n / 1_000),
        1_000_000..1_000_000_000 => format!("{} MB", n / 1_000_000),
        // one place after the point, and none where it would be a zero: "3 GB" beside "171 GB"
        1_000_000_000..100_000_000_000 => format!("{:.1}", n as f64 / 1e9).trim_end_matches(".0").to_owned() + " GB",
        _ => format!("{} GB", n / 1_000_000_000),
    }
}
/// 90 is "1 Minute 30 Seconds".
pub fn seconds(n: i64) -> String {
    let one = |n: i64, what: &str| format!("{n} {what}{}", if n == 1 { "" } else { "s" });
    let parts = [(n / 86_400, "Day"), (n / 3600 % 24, "Hour"), (n / 60 % 60, "Minute"), (n % 60, "Second")];
    let parts: Vec<String> = parts.iter().filter(|p| p.0 > 0).take(2).map(|p| one(p.0, p.1)).collect();
    if parts.is_empty() {
        "0 Seconds".into()
    } else {
        parts.join(" ")
    }
}
/// Days since 1970, in the calendar of today.
pub fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let (era, of) = (y.div_euclid(400), y.rem_euclid(400));
    let day = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146_097 + of * 365 + of / 4 - of / 100 + day - 719_468
}
pub fn days_in(y: i64, m: i64) -> i64 {
    days(y + m / 12, m % 12 + 1, 1) - days(y, m, 1)
}
/// Year, month, day, hour, minute of a time that already has its distance to UTC in it.
pub fn date(unix: i64) -> (i64, i64, i64, i64, i64) {
    let (day, rest) = (unix.div_euclid(86_400), unix.rem_euclid(86_400));
    let mut y = 1970 + day * 400 / 146_097;
    while days(y, 1, 1) > day {
        y -= 1;
    }
    while days(y + 1, 1, 1) <= day {
        y += 1;
    }
    let m = (1..=12).rev().find(|m| days(y, *m, 1) <= day).unwrap_or(1);
    (y, m, day - days(y, m, 1) + 1, rest / 3600, rest / 60 % 60)
}
/// How long ago.
pub fn ago(then: i64, now: i64) -> String {
    match now - then {
        ..60 => "Just Now".into(),
        s => seconds(s).split(' ').take(2).collect::<Vec<_>>().join(" ") + " Ago",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers() {
        assert_eq!(
            [bytes(999), bytes(1_500), bytes(2_500_000), bytes(3_500_000_000), bytes(9_960_000_000), bytes(228_000_000_000)],
            ["999 B", "1 KB", "2 MB", "3.5 GB", "10 GB", "228 GB"]
        );
        assert_eq!(
            [seconds(0), seconds(15), seconds(60), seconds(90), seconds(7200), seconds(273_900)],
            ["0 Seconds", "15 Seconds", "1 Minute", "1 Minute 30 Seconds", "2 Hours", "3 Days 4 Hours"]
        );
        assert_eq!([ago(0, 5), ago(0, 7300)], ["Just Now", "2 Hours Ago"]);
    }
    #[test]
    fn calendar() {
        assert_eq!(days(1970, 1, 1), 0);
        assert_eq!((days_in(2026, 2), days_in(2028, 2), days_in(2026, 12), days_in(2026, 11)), (28, 29, 31, 30));
        assert_eq!(date(1_797_159_600), (2026, 12, 13, 11, 0));
        for d in (-1000..60_000).step_by(13) {
            let (y, m, day, ..) = date(d * 86_400);
            assert_eq!(days(y, m, day), d);
        }
    }
}
