//! Days and what they are called. A day is the number of days since 1970 on the wall clock.

const WEEKDAYS: [&str; 7] = ["Thursday", "Friday", "Saturday", "Sunday", "Monday", "Tuesday", "Wednesday"];
const MONTHS: [&str; 12] =
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// Year, month (0 to 11) and day of the month.
pub fn date(day: i64) -> (i64, usize, i64) {
    // the usual way: years that begin in March, so that the leap day is the last one
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = (mp + 2) % 12;
    (yoe + era * 400 + (month < 2) as i64, month as usize, doy - (153 * mp + 2) / 5 + 1)
}
pub fn weekday(day: i64) -> &'static str {
    WEEKDAYS[day.rem_euclid(7) as usize]
}
/// "December 12"
pub fn month_day(day: i64) -> String {
    let (_, m, d) = date(day);
    format!("{} {d}", MONTHS[m])
}
/// "November 2026"
pub fn month(day: i64) -> String {
    let (y, m, _) = date(day);
    format!("{} {y}", MONTHS[m])
}
/// "Today", "Saturday", "November 18", and with the year when it is another one.
pub fn short(day: i64, today: i64) -> String {
    match today - day {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        2..=6 => weekday(day).into(),
        _ if date(day).0 == date(today).0 => month_day(day),
        _ => format!("{}, {}", month_day(day), date(day).0),
    }
}
/// "14:40"
pub fn clock(when: i64) -> String {
    let m = when.rem_euclid(86_400) / 60;
    format!("{}:{:02}", m / 60, m % 60)
}

/// What stands together under one heading: each day of the last week, older ones by month.
pub fn same_section(a: i64, b: i64, today: i64) -> bool {
    a == b || (a < today - 6 && b < today - 6 && date(a).0 == date(b).0 && date(a).1 == date(b).1)
}
/// The heading of photos from `last` back to `first`, and what stands beside it.
pub fn heading(first: i64, last: i64, today: i64) -> (String, String) {
    if last >= today - 6 {
        let title = if last > today { weekday(last).into() } else { short(last, today) };
        return (title, month_day(last));
    }
    let (a, b) = (date(first).2, date(last).2);
    (month(last), if a == b { month_day(last) } else { format!("{a} to {b}") })
}

#[cfg(test)]
mod tests {
    use super::*;
    const TODAY: i64 = 20_799; // December 12, 2026, a Saturday

    #[test]
    fn dates() {
        assert_eq!(date(0), (1970, 0, 1));
        assert_eq!(date(TODAY), (2026, 11, 12));
        assert_eq!((date(11_016), date(11_017)), ((2000, 1, 29), (2000, 2, 1)));
        assert_eq!(date(-1), (1969, 11, 31));
        assert_eq!(weekday(TODAY), "Saturday");
        // every day follows the one before
        for d in -1000..40_000 {
            let (a, b) = (date(d), date(d + 1));
            assert!(
                b == (a.0, a.1, a.2 + 1) || b.2 == 1 && a.2 >= 28 && (b.1 == a.1 + 1 && b.0 == a.0 || b.1 == 0 && b.0 == a.0 + 1),
                "{d}"
            );
        }
        assert_eq!(clock(TODAY * 86_400 + 9 * 3600 + 300), "9:05");
    }
    #[test]
    fn headings() {
        let h = |a, b| heading(TODAY - a, TODAY - b, TODAY);
        let s = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(h(0, 0), s("Today", "December 12"));
        assert_eq!(h(1, 1), s("Yesterday", "December 11"));
        assert_eq!(h(6, 6), s("Sunday", "December 6"));
        assert_eq!(h(24, 13), s("November 2026", "18 to 29"));
        assert_eq!(h(13, 13), s("November 2026", "November 29"));
        assert_eq!((short(TODAY - 24, TODAY), short(TODAY - 400, TODAY)), ("November 18".into(), "November 7, 2025".into()));
        assert!(same_section(TODAY - 13, TODAY - 24, TODAY) && !same_section(TODAY - 1, TODAY, TODAY));
        assert!(!same_section(TODAY - 7, TODAY - 13, TODAY) && !same_section(TODAY - 24, TODAY - 24 - 365, TODAY));
    }
}
