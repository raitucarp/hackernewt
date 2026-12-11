//! Snoozing until a time rather than for a number of days: this evening,
//! the weekend or Monday morning, on this computer's clock. Each is offered
//! only while it is still ahead: the evening before 5 pm, the weekend on a
//! weekday.

use jiff::civil::{Date, Weekday};
use jiff::{ToSpan as _, ZonedDateTime as Zoned};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Evening,
    Weekend,
    Monday,
}

pub const ALL: [When; 3] = [When::Evening, When::Weekend, When::Monday];

impl When {
    /// The menu entry.
    pub fn label(self) -> &'static str {
        match self {
            When::Evening => "Until this evening",
            When::Weekend => "Until the weekend",
            When::Monday => "Until Monday morning",
        }
    }

    /// What the message says.
    pub fn phrase(self) -> &'static str {
        match self {
            When::Evening => "until this evening",
            When::Weekend => "until Saturday morning",
            When::Monday => "until Monday morning",
        }
    }

    /// When it comes, seen from `now`, or nothing when it isn't ahead.
    pub fn after(self, now: &Zoned) -> Option<Zoned> {
        let today = now.date();
        // Monday is 1, Sunday 7.
        let day = i64::from(today.weekday().to_monday_one_offset());
        let at = |date: Date, hour: i8| date.at(hour, 0, 0, 0).to_zoned_datetime(now.time_zone().clone()).ok();
        let ahead = |days: i64| today.checked_add(days.days()).ok();
        match self {
            When::Evening => (now.hour() < 17).then(|| at(today, 19)).flatten(),
            When::Weekend => (today.weekday() != Weekday::Saturday && today.weekday() != Weekday::Sunday).then(|| ahead(6 - day).and_then(|d| at(d, 9))).flatten(),
            When::Monday => ahead(8 - day).and_then(|d| at(d, 8)),
        }
    }
}

/// The choices still ahead of `now`, with the second each one ends.
pub fn choices(now: &Zoned) -> Vec<(When, i64)> {
    ALL.iter().filter_map(|when| Some((*when, when.after(now)?.timestamp().as_second()))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> Zoned {
        format!("{text}[UTC]").parse().unwrap()
    }

    #[test]
    fn picks_the_next_evening_weekend_and_monday() {
        // A Wednesday afternoon.
        let now = at("2026-12-09T14:00");
        let ends: Vec<String> = ALL.iter().map(|w| w.after(&now).unwrap().datetime().to_string()).collect();
        assert_eq!(ends, ["2026-12-09T19:00:00", "2026-12-12T09:00:00", "2026-12-14T08:00:00"]);
    }

    #[test]
    fn leaves_out_what_has_passed() {
        // A Saturday evening: no evening, no weekend, Monday still.
        let now = at("2026-12-12T18:30");
        assert_eq!(choices(&now).iter().map(|(w, _)| *w).collect::<Vec<_>>(), [When::Monday]);
        // A Monday morning: next Monday is a week ahead.
        assert_eq!(When::Monday.after(&at("2026-12-14T07:00")).unwrap().date().to_string(), "2026-12-21");
    }
}
