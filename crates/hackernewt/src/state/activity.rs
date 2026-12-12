//! A person's activity: how many posts (stories and comments) they made on
//! each of the last 30 days, from Hacker News's search, for the sparkline
//! on profiles and hover cards (see `ui::sparkline`). Asked once an hour
//! a person, and only while their profile or card is showing.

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
        cx.default_global::<Activity>().known.insert(name.to_string(), (now, Some(made_up)));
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
            cx.default_global::<Activity>().known.insert(name, (now, Some(days(&times, now))));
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
}
