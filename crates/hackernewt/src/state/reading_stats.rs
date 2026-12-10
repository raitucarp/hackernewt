//! Reading stats, worked out from the reading history: stories opened on
//! each of the last two weeks' days, the hours you read at, and the sites
//! you read most. Each story counts once, on its last visit.

use std::collections::HashMap;

use jiff::Timestamp;
use jiff::tz::TimeZone;

/// Days in the bar chart.
pub const DAYS: usize = 14;

#[derive(Debug, Default, PartialEq)]
pub struct Stats {
    /// Stories opened each day, today last.
    pub days: [u32; DAYS],
    /// Stories opened in each hour of the day, on this computer's clock.
    pub hours: [u32; 24],
    /// The most read sites, most first, at most five.
    pub sites: Vec<(String, u32)>,
    /// Days in a row, up to today, with a story opened.
    pub streak: u32,
}

impl Stats {
    pub fn this_week(&self) -> u32 {
        self.days[DAYS - 7..].iter().sum()
    }

    pub fn last_week(&self) -> u32 {
        self.days[..DAYS - 7].iter().sum()
    }
}

/// Stats for visits at `times` (with each story's site, if it has one),
/// seen from `now` in the time zone `tz`.
pub fn of(visits: &[(i64, Option<String>)], now: i64, tz: &TimeZone) -> Stats {
    let local = |t: i64| Timestamp::from_second(t).ok().map(|at| at.to_zoned_datetime(tz.clone()));
    let Some(today) = local(now).map(|z| z.date()) else { return Stats::default() };
    let mut stats = Stats::default();
    let mut sites: HashMap<&str, u32> = HashMap::new();
    for (at, site) in visits {
        let Some(when) = local(*at) else { continue };
        stats.hours[when.hour() as usize] += 1;
        if let Ok(ago) = today.since(when.date()).map(|span| span.get_days())
            && (0..DAYS as i32).contains(&ago)
        {
            stats.days[DAYS - 1 - ago as usize] += 1;
        }
        if let Some(site) = site {
            *sites.entry(site.as_str()).or_default() += 1;
        }
    }
    let mut sites: Vec<(String, u32)> = sites.into_iter().map(|(s, n)| (s.to_string(), n)).collect();
    sites.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    sites.truncate(5);
    stats.sites = sites;
    stats.streak = stats.days.iter().rev().take_while(|n| **n > 0).count() as u32;
    stats
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 86_400;
    // 2026-12-10 12:00 UTC.
    const NOW: i64 = 1_796_904_000;

    #[test]
    fn counts_days_hours_sites_and_streak() {
        let site = |s: &str| Some(s.to_string());
        let visits =
            [(NOW, site("a.com")), (NOW - 3600, site("b.com")), (NOW - DAY, site("a.com")), (NOW - 2 * DAY, None), (NOW - 9 * DAY, site("a.com")), (NOW - 40 * DAY, site("c.com"))];
        let stats = of(&visits, NOW, &TimeZone::UTC);
        assert_eq!(&stats.days[DAYS - 3..], &[1, 1, 2]);
        assert_eq!((stats.this_week(), stats.last_week(), stats.streak), (4, 1, 3));
        assert_eq!((stats.hours[12], stats.hours[11]), (5, 1));
        assert_eq!(stats.sites, [("a.com".to_string(), 3), ("b.com".to_string(), 1), ("c.com".to_string(), 1)]);
    }
}
