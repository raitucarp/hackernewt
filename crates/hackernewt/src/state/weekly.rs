//! The weekly reading report: what your last seven days held (stories read
//! against the week before, the busiest day, top sites, minutes of
//! articles, highlights kept, posts saved), shown as a card on History.
//! On Sunday evenings a notification sums it up; clicking it opens the card.

use std::collections::HashMap;
use std::time::Duration;

use gpui_kit::{App, AppContext as _, Global, SystemNotification};
use jiff::Timestamp;
use jiff::tz::TimeZone;

use super::{AppState, Route, collections, highlights, prefs, reading, reading_time};

/// The ISO week the last report went out, as `2026-W50`.
const SENT_KEY: &str = "weekly.sent";
const TAG: &str = "weekly";
/// The hour on Sunday from which the report may go out.
const EVENING: i8 = 18;
const EVERY: Duration = Duration::from_secs(600);

/// One week's reading.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Week {
    pub stories: usize,
    pub before: usize,
    /// The weekday with the most stories opened, and how many.
    pub busiest: Option<(String, usize)>,
    pub sites: Vec<(String, usize)>,
    /// Minutes of the articles you opened whose length is known.
    pub minutes: usize,
    pub highlights: usize,
    pub saved: usize,
}

impl Week {
    /// "Up 20% on the week before", or down, or nothing to compare.
    pub fn trend(&self) -> Option<String> {
        match (self.stories, self.before) {
            (_, 0) => None,
            (w, b) if w >= b => Some(format!("up {}% on the week before", (w - b) * 100 / b)),
            (w, b) => Some(format!("down {}% on the week before", (b - w) * 100 / b)),
        }
    }
}

/// Opened the card from the notification: History shows it once.
#[derive(Default)]
pub struct Pending(pub bool);

impl Global for Pending {}

/// Days from `t` back to `now`'s day, in `tz` (0 = today), as History's
/// chart counts them.
fn days_ago(t: i64, now: i64, tz: &TimeZone) -> Option<i32> {
    let day = |t: i64| Timestamp::from_second(t).ok().map(|at| at.to_zoned_datetime(tz.clone()).date());
    day(now)?.since(day(t)?).ok().map(|span| span.get_days())
}

/// The week up to `now` (today and the six days before) from visits
/// `(time, site, article minutes)`, and the times highlights were kept and
/// posts saved.
pub fn of(visits: &[(i64, Option<String>, Option<usize>)], kept: &[i64], saved: &[i64], now: i64, tz: &TimeZone) -> Week {
    let within = |t: i64, days: std::ops::Range<i32>| days_ago(t, now, tz).is_some_and(|d| days.contains(&d));
    let this = |t: i64| within(t, 0..7);
    let mut week = Week { before: visits.iter().filter(|(t, ..)| within(*t, 7..14)).count(), ..Week::default() };
    let (mut days, mut sites): (HashMap<String, usize>, HashMap<&str, usize>) = Default::default();
    for (at, site, minutes) in visits.iter().filter(|(t, ..)| this(*t)) {
        week.stories += 1;
        week.minutes += minutes.unwrap_or(0);
        if let Ok(when) = Timestamp::from_second(*at) {
            *days.entry(when.to_zoned_datetime(tz.clone()).strftime("%A").to_string()).or_default() += 1;
        }
        if let Some(site) = site {
            *sites.entry(site).or_default() += 1;
        }
    }
    week.busiest = days.into_iter().max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)));
    let mut sites: Vec<(String, usize)> = sites.into_iter().map(|(s, n)| (s.to_string(), n)).collect();
    sites.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    sites.truncate(3);
    week.sites = sites;
    week.highlights = kept.iter().filter(|t| this(**t)).count();
    week.saved = saved.iter().filter(|t| this(**t)).count();
    week
}

/// This week, from the reading history, highlights and saved posts.
pub fn now(cx: &App) -> Week {
    let store = AppState::items(cx).read(cx);
    let visits: Vec<_> = reading::history(cx)
        .into_iter()
        .map(|(id, m)| {
            let item = store.get(id);
            (m.at, item.and_then(|i| i.domain()), item.and_then(|i| reading_time::article(i, cx)))
        })
        .collect();
    let kept: Vec<i64> = highlights::list(cx).iter().map(|h| (h.id / 1000) as i64).collect();
    let saved: Vec<i64> = collections::library(cx).collections.iter().flat_map(|c| c.items.iter().map(|b| b.added)).collect();
    of(&visits, &kept, &saved, hn_cache::now(), &TimeZone::system())
}

/// Where clicking the report's notification goes: History, with the card.
pub fn route(tag: &str, cx: &mut App) -> Option<Route> {
    (tag == TAG).then(|| {
        cx.set_global(Pending(true));
        Route::History
    })
}

/// Start watching for Sunday evening (not in the demo).
pub fn init(cx: &mut App) {
    if crate::demo::get(cx).is_some() {
        return;
    }
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(EVERY).await;
            cx.update(|cx| {
                let at = jiff::ZonedDateTime::now();
                let key = format!("{}-W{:02}", at.date().iso_week_date().year(), at.date().iso_week_date().week());
                let sent: Option<String> = AppState::hub(cx).store().setting(SENT_KEY);
                if prefs::get(cx).weekly_report && at.weekday() == jiff::civil::Weekday::Sunday && at.hour() >= EVENING && sent.as_deref() != Some(&key) {
                    send(key, cx);
                }
            });
        }
    })
    .detach();
}

fn send(key: String, cx: &mut App) {
    let store = AppState::hub(cx).store().clone();
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(SENT_KEY, &key) {
            log::warn!("could not note the weekly report: {err}");
        }
    })
    .detach();
    let week = now(cx);
    if week.stories == 0 {
        return;
    }
    let mut body = week.trend().map(|t| format!("That's {t}.")).unwrap_or_default();
    if let Some((site, _)) = week.sites.first() {
        body = format!("{body} Most from {site}.").trim().to_string();
    }
    let note = SystemNotification { tag: TAG.into(), title: format!("Your week: {} stories read", week.stories).into(), body: body.into(), actions: Vec::new() };
    super::quiet::show(note, ("weekly report", "weekly reports"), cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 86_400;
    // Thursday 2026-12-10 12:00 UTC.
    const NOW: i64 = 1_796_904_000;

    #[test]
    fn sums_up_the_last_seven_days() {
        let s = |x: &str| Some(x.to_string());
        let visits = [(NOW, s("a.com"), Some(5)), (NOW - 3600, s("b.com"), None), (NOW - 2 * DAY, s("a.com"), Some(3)), (NOW - 8 * DAY, None, None), (NOW - 20 * DAY, None, None)];
        let week = of(&visits, &[NOW - DAY, NOW - 9 * DAY], &[NOW], NOW, &TimeZone::UTC);
        assert_eq!((week.stories, week.before, week.minutes, week.highlights, week.saved), (3, 1, 8, 1, 1));
        assert_eq!(week.busiest, Some(("Thursday".to_string(), 2)));
        assert_eq!(week.sites[0], ("a.com".to_string(), 2));
        assert_eq!(week.trend().as_deref(), Some("up 200% on the week before"));
    }
}
