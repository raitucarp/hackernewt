//! Relative ("3m", "2h") and calendar dates, worked out by hand; the full
//! timestamps and day headings use this computer's time zone (via jiff).

use hn_cache::now;
use jiff::Timestamp;
use jiff::tz::TimeZone;

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTHS_LONG: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// Compact relative time in the style of modern feeds: `now`, `45s`, `12m`,
/// `3h`, `6d`, then a date (`Mar 4`, or `Mar 4, 2019` for other years).
pub fn ago(unix: i64) -> String {
    let secs = (now() - unix).max(0);
    match secs {
        0..=4 => "now".into(),
        5..=59 => format!("{secs}s"),
        60..=3599 => format!("{}m", secs / 60),
        3600..=86_399 => format!("{}h", secs / 3600),
        86_400..=604_799 => format!("{}d", secs / 86_400),
        _ => {
            let (y, m, d) = civil(unix);
            let (this_year, _, _) = civil(now());
            if y == this_year {
                format!("{} {d}", MONTHS[m - 1])
            } else {
                format!("{} {d}, {y}", MONTHS[m - 1])
            }
        }
    }
}

/// [`ago`] as a phrase: `3h ago`, `now`, `on Mar 4`.
pub fn ago_phrase(unix: i64) -> String {
    let ago = ago(unix);
    match ago.as_str() {
        "now" => ago,
        _ if ago.starts_with(|c: char| c.is_ascii_digit()) && !ago.contains(' ') => format!("{ago} ago"),
        _ => format!("on {ago}"),
    }
}

/// `Joined March 2007`.
pub fn joined(unix: i64) -> String {
    let (y, m, _) = civil(unix);
    format!("Joined {} {y}", MONTHS_LONG[m - 1])
}

/// The day, `2024-03-04` (UTC).
pub fn day(unix: i64) -> String {
    let (y, m, d) = civil(unix);
    format!("{y}-{m:02}-{d:02}")
}

/// A heading for the day of `unix` seen from `now`, on this computer's
/// calendar: `Today`, `Yesterday`, a weekday within the week, then
/// `March 4` (or `March 4, 2019`).
pub fn day_heading(unix: i64, now: i64) -> String {
    day_heading_in(unix, now, &TimeZone::system())
}

/// [`day_heading`] in the time zone `tz`.
fn day_heading_in(unix: i64, now: i64, tz: &TimeZone) -> String {
    let date = |t: i64| Timestamp::from_second(t).ok().map(|at| at.to_zoned_datetime(tz.clone()).date());
    let (Some(day), Some(today)) = (date(unix), date(now)) else { return String::new() };
    match today.since(day).map(|span| span.get_days()).unwrap_or(-1) {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        2..=6 => day.strftime("%A").to_string(),
        _ if day.year() == today.year() => day.strftime("%B %-d").to_string(),
        _ => day.strftime("%B %-d, %Y").to_string(),
    }
}

/// Full timestamp for tooltips, on this computer's clock:
/// `Monday, March 4, 2024 at 17:05`.
pub fn full(unix: i64) -> String {
    match Timestamp::from_second(unix) {
        Ok(at) => at.to_zoned_datetime(TimeZone::system()).strftime("%A, %B %-d, %Y at %H:%M").to_string(),
        Err(_) => String::new(),
    }
}

/// Days-from-epoch to civil date (Howard Hinnant's algorithm).
fn civil(unix: i64) -> (i64, usize, i64) {
    let z = unix.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m as usize, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(1_160_418_092), (2006, 10, 9));
        assert_eq!(joined(1_160_418_092), "Joined October 2006");
    }

    #[test]
    fn day_headings() {
        // 2024-03-07 was a Thursday.
        let now = 1_709_812_800 + 3600;
        let heading = |unix| day_heading_in(unix, now, &TimeZone::UTC);
        assert_eq!(heading(now - 60), "Today");
        assert_eq!(heading(now - 86_400), "Yesterday");
        assert_eq!(heading(now - 3 * 86_400), "Monday");
        assert_eq!(heading(now - 30 * 86_400), "February 6");
        assert_eq!(heading(1_160_418_092), "October 9, 2006");
    }
}
