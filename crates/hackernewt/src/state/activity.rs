//! A person's activity: how many posts (stories and comments) they made on
//! each of the last 30 days, from Hacker News's search, for the sparkline
//! on profiles and hover cards (see `ui::sparkline`). Asked once an hour
//! a person, and only while their profile or card is showing. The same
//! posts give the hour of the day they usually post at, here.

use std::collections::HashMap;

use gpui_kit::{App, Global};
use hn_api::algolia::{SearchQuery, SearchSort};

use super::AppState;

/// Days in the line.
pub const DAYS: usize = 30;
const DAY: i64 = 86_400;
/// How long a count is kept before asking again.
const FRESH: i64 = 3600;
/// The most posts counted; past that the line is full anyway.
const MOST: u32 = 1000;

#[derive(Default)]
struct Activity {
    /// Name → (when asked, posts a day, oldest first); `None` while asking.
    known: HashMap<String, (i64, Option<[u16; DAYS]>)>,
    /// Name → posts by the hour of the day they were made, here.
    hours: HashMap<String, [u16; 24]>,
}

impl Global for Activity {}

/// Posts a day over the 30 days up to `now`, today last, from post times.
pub fn days(times: &[i64], now: i64) -> [u16; DAYS] {
    let mut out = [0u16; DAYS];
    for t in times {
        let ago = (now - t).div_euclid(DAY);
        if (0..DAYS as i64).contains(&ago) {
            out[DAYS - 1 - ago as usize] += 1;
        }
    }
    out
}

/// Posts by local hour of the day, from post times.
pub fn hours(times: &[i64], tz: &jiff::tz::TimeZone) -> [u16; 24] {
    let mut out = [0u16; 24];
    for at in times.iter().filter_map(|t| jiff::Timestamp::from_second(*t).ok()) {
        out[at.to_zoned_datetime(tz.clone()).hour() as usize] += 1;
    }
    out
}

/// The hour most posts come around (it and the hours either side), once
/// there are enough posts to tell and that hour stands out.
pub fn usual_hour(hours: &[u16; 24]) -> Option<u8> {
    let total: u32 = hours.iter().map(|n| u32::from(*n)).sum();
    let around = |h: usize| [23, 0, 1].iter().map(|d| u32::from(hours[(h + d) % 24])).sum::<u32>();
    let best = (0..24).max_by_key(|h| (around(*h), u32::from(hours[*h])))?;
    (total >= 8 && around(best) * 24 >= total * 3 * 2).then_some(best as u8)
}

/// The hour `name` usually posts around, when known.
pub fn usual(name: &str, cx: &App) -> Option<u8> {
    usual_hour(cx.try_global::<Activity>()?.hours.get(name)?)
}

/// `name`'s posts a day, when known.
pub fn get(name: &str, cx: &App) -> Option<[u16; DAYS]> {
    cx.try_global::<Activity>()?.known.get(name)?.1
}

/// Ask for `name`'s last 30 days, unless asked within the hour.
pub fn ensure(name: &str, cx: &mut App) {
    let now = hn_cache::now();
    if name.is_empty() || cx.try_global::<Activity>().and_then(|a| a.known.get(name)).is_some_and(|(at, _)| now - at < FRESH) {
        return;
    }
    if crate::ui::offline_note::offline(cx) && crate::demo::get(cx).is_none() {
        return;
    }
    if let Some(made_up) = cx.try_global::<DemoSeed>().map(|s| demo_days(name, s.0)) {
        let hours = demo_hours(name);
        let activity = cx.default_global::<Activity>();
        activity.known.insert(name.to_string(), (now, Some(made_up)));
        activity.hours.insert(name.to_string(), hours);
        return;
    }
    cx.default_global::<Activity>().known.insert(name.to_string(), (now, None));
    let query = SearchQuery::new(String::new()).sort(SearchSort::Date).author(name.to_string()).since(now - DAYS as i64 * DAY).per_page(MOST);
    let ask = AppState::hub(cx).search(query);
    let name = name.to_string();
    cx.spawn(async move |cx| {
        let found = ask.await;
        cx.update(|cx| {
            let times: Vec<i64> = found.map(|f| f.hits.iter().map(|h| h.created_at_i).collect()).unwrap_or_default();
            let activity = cx.default_global::<Activity>();
            activity.hours.insert(name.clone(), hours(&times, &jiff::tz::TimeZone::system()));
            activity.known.insert(name, (now, Some(days(&times, now))));
            cx.refresh_windows();
        });
    })
    .detach();
}

/// Demo mode: made-up days for everyone, from a seed and the name.
struct DemoSeed(u64);

impl Global for DemoSeed {}

fn demo_days(name: &str, seed: u64) -> [u16; DAYS] {
    let mut state = name.bytes().fold(seed, |s, b| s.wrapping_mul(31).wrapping_add(u64::from(b)));
    std::array::from_fn(|_| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        [0, 0, 1, 1, 1, 2, 2, 3, 4, 6][(state >> 33) as usize % 10]
    })
}

/// Demo mode: most posts around an hour from the name, a few at others.
fn demo_hours(name: &str) -> [u16; 24] {
    let peak = 8 + name.bytes().map(usize::from).sum::<usize>() % 14;
    std::array::from_fn(|h| match (h + 24 - peak) % 24 {
        0 => 7,
        1 | 23 => 4,
        2 | 22 => 2,
        d => u16::from(d % 7 == 0),
    })
}

/// Demo mode: `"activity_seed": 3`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    if let Some(seed) = app.get("activity_seed").and_then(|v| v.as_u64()) {
        cx.set_global(DemoSeed(seed));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_posts_by_day() {
        let now = 1_796_904_000;
        let line = days(&[now, now - 60, now - DAY - 5, now - 29 * DAY, now - 40 * DAY], now);
        assert_eq!((line[DAYS - 1], line[DAYS - 2], line[0]), (2, 1, 1));
        assert_eq!(line.iter().map(|n| *n as u32).sum::<u32>(), 4);
    }

    #[test]
    fn finds_the_usual_hour_only_when_it_stands_out() {
        let mut hours = [0u16; 24];
        (hours[13], hours[14], hours[15], hours[2]) = (3, 5, 2, 1);
        assert_eq!(usual_hour(&hours), Some(14));
        assert_eq!(usual_hour(&[1; 24]), None);
        assert_eq!(usual_hour(&[0; 24]), None);
    }
}
