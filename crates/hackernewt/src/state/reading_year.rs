//! The reading year: a grid of the last 53 weeks, Monday to Sunday, with
//! how many stories you opened each day, and the streaks in it (days in a
//! row with a story opened). From the reading history, so each story
//! counts once, on its last visit. With the streak freeze on, one day off
//! a week (Monday to Sunday) keeps a run going instead of ending it.

use std::collections::HashMap;

use gpui_kit::{App, Global};
use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan as _};

/// Weeks in the grid, this one last.
pub const WEEKS: usize = 53;

#[derive(Debug, Default, PartialEq)]
pub struct Year {
    /// The Monday the grid starts on.
    pub start: Option<Date>,
    /// Stories opened each day, a week a column (oldest first), Monday
    /// first; days after today are `None`.
    pub weeks: Vec<[Option<u32>; 7]>,
    pub days_read: u32,
    pub stories: u32,
    pub longest: u32,
    /// The run up to today, or up to yesterday while today has none yet.
    pub current: u32,
    /// Days off the streak freeze spent on keeping a run going.
    pub frozen: Vec<Date>,
}

impl Year {
    /// The day at `week`, `day` (0 = Monday).
    pub fn date(&self, week: usize, day: usize) -> Option<Date> {
        self.start?.checked_add(((week * 7 + day) as i64).days()).ok()
    }
}

/// The year up to `now`'s day in `tz`, from the times of visits; with
/// `freeze`, a day off a week keeps a run.
pub fn of(times: &[i64], now: i64, tz: &TimeZone, freeze: bool) -> Year {
    let date = |t: i64| Timestamp::from_second(t).ok().map(|at| at.to_zoned_datetime(tz.clone()).date());
    let Some(today) = date(now) else { return Year::default() };
    let back = (WEEKS as i64 - 1) * 7 + today.weekday().to_monday_zero_offset() as i64;
    let Ok(start) = today.checked_sub(back.days()) else { return Year::default() };
    let mut counts: HashMap<Date, u32> = HashMap::new();
    for day in times.iter().filter_map(|t| date(*t)).filter(|d| (start..=today).contains(d)) {
        *counts.entry(day).or_default() += 1;
    }
    let mut year = Year { start: Some(start), ..Year::default() };
    let (mut run, mut day) = (0u32, start);
    // The week whose day off is spent, and a day off not yet bridged.
    let (mut spent, mut pending): (Option<Date>, Option<Date>) = (None, None);
    for _ in 0..WEEKS {
        let mut column = [None; 7];
        for slot in &mut column {
            if day > today {
                break;
            }
            let n = counts.get(&day).copied().unwrap_or(0);
            *slot = Some(n);
            year.stories += n;
            let monday = day.checked_sub((day.weekday().to_monday_zero_offset() as i64).days()).ok();
            if day == today && n == 0 {
                // Today isn't over: the run so far stands.
                year.current = run;
            } else if n > 0 {
                run += 1;
                year.days_read += 1;
                year.frozen.extend(pending.take());
            } else if freeze && run > 0 && pending.is_none() && spent != monday {
                (spent, pending) = (monday, Some(day));
            } else {
                (run, pending) = (0, None);
            }
            year.longest = year.longest.max(run);
            if day == today && n > 0 {
                year.current = run;
            }
            day = day.tomorrow().unwrap_or(day);
        }
        year.weeks.push(column);
    }
    // A day off still holding the run up to now.
    year.frozen.extend(pending.filter(|_| year.current > 0));
    year
}

/// How dark a day's square is: 0 (none) to 4.
pub fn level(n: u32) -> u8 {
    match n {
        0 => 0,
        1 => 1,
        2..=3 => 2,
        4..=6 => 3,
        _ => 4,
    }
}

/// Demo mode: made-up visit times for the year before the fixture's, so
/// the grid has something to show.
struct Extra(Vec<i64>);

impl Global for Extra {}

/// The demo's made-up times, if any.
pub fn extra(cx: &App) -> &[i64] {
    cx.try_global::<Extra>().map_or(&[], |e| &e.0)
}

/// Demo mode: `"reading_year": {"days": 300, "seed": 7}` reads a few
/// stories on most of the `days` before the last fortnight.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(year) = app.get("reading_year") else { return };
    let days = year.get("days").and_then(|v| v.as_i64()).unwrap_or(300);
    let mut seed = year.get("seed").and_then(|v| v.as_u64()).unwrap_or(7);
    let now = hn_cache::now();
    let mut times = Vec::new();
    for ago in 14..days {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        let n = [0, 0, 1, 1, 2, 2, 3, 4, 5, 8][(seed >> 33) as usize % 10];
        times.extend((0..n).map(|i| now - ago * 86_400 - i * 1800));
    }
    cx.set_global(Extra(times));
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 86_400;
    // Thursday 2026-12-10 12:00 UTC.
    const NOW: i64 = 1_796_904_000;

    #[test]
    fn lays_out_weeks_and_counts_streaks() {
        let times = [NOW, NOW - DAY, NOW - DAY - 60, NOW - 2 * DAY, NOW - 10 * DAY, NOW - 11 * DAY, NOW - 400 * DAY];
        let year = of(&times, NOW, &TimeZone::UTC, false);
        assert_eq!(year.weeks.len(), WEEKS);
        assert_eq!(year.start.map(|d| d.weekday()), Some(jiff::civil::Weekday::Monday));
        let last = year.weeks[WEEKS - 1];
        assert_eq!(last, [Some(0), Some(1), Some(2), Some(1), None, None, None]);
        assert_eq!((year.days_read, year.stories, year.longest, year.current), (5, 6, 3, 3));
        assert_eq!(year.date(WEEKS - 1, 3), Some(jiff::civil::date(2026, 12, 10)));
    }

    #[test]
    fn keeps_yesterdays_streak_until_today_ends() {
        let year = of(&[NOW - DAY, NOW - 2 * DAY], NOW, &TimeZone::UTC, false);
        assert_eq!(year.current, 2);
        assert_eq!(of(&[NOW - 3 * DAY], NOW, &TimeZone::UTC, false).current, 0);
        assert_eq!((level(0), level(1), level(3), level(5), level(20)), (0, 1, 2, 3, 4));
    }

    #[test]
    fn a_day_off_a_week_keeps_the_run_with_the_freeze() {
        // Thu 10 read, Wed 9 off, Tue 8 and Mon 7 read, Sun 6 off, Sat 5 off.
        let times = [NOW, NOW - 2 * DAY, NOW - 3 * DAY, NOW - 6 * DAY];
        let plain = of(&times, NOW, &TimeZone::UTC, false);
        assert_eq!((plain.current, plain.longest), (1, 2));
        let frozen = of(&times, NOW, &TimeZone::UTC, true);
        assert_eq!((frozen.current, frozen.longest), (3, 3));
        assert_eq!(frozen.frozen, [jiff::civil::date(2026, 12, 9)]);
        // A second day off in the same week ends it.
        let twice = of(&[NOW, NOW - 2 * DAY, NOW - 4 * DAY], NOW, &TimeZone::UTC, true);
        assert_eq!((twice.current, twice.longest), (1, 2));
    }
}
