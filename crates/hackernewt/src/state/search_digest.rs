//! The saved-search digest: with its switch on, saved searches stop
//! notifying one by one as they find posts. What each finds adds up
//! instead, and at 8:00 (or the first check after) one system
//! notification names them all with their counts; clicking it runs the
//! search that found the most. Once a day at most, held by quiet hours
//! like any other. The day last told is kept in the cache's settings;
//! the counts are not, as the first count after starting only sets
//! where to count from.

use std::collections::BTreeMap;
use std::time::Duration;

use gpui_kit::{App, Global, SystemNotification};

use super::{AppState, flags};
use crate::util::format::noun;

const TOLD: &str = "search_digest_told";
const TAG: &str = "search-digest";
/// The hour, here, from which the digest may come.
const FROM: i8 = 8;
const EVERY: Duration = Duration::from_secs(10 * 60);

#[derive(Default)]
struct Digest {
    told: String,
    /// New posts each search found since the last digest.
    found: BTreeMap<String, u64>,
    /// The search the last digest opens.
    top: Option<String>,
}

impl Global for Digest {}

pub fn init(cx: &mut App) {
    let told = AppState::hub(cx).store().setting(TOLD).unwrap_or_default();
    cx.set_global(Digest { told, ..Digest::default() });
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(EVERY).await;
            cx.update(tick);
        }
    })
    .detach();
}

/// Whether saved searches wait for the morning digest.
pub fn on(cx: &App) -> bool {
    flags::get(flags::SEARCH_DIGEST, false, cx)
}

/// Keep `new` posts `text` found for the next digest.
pub fn hold(text: &str, new: u64, cx: &mut App) {
    *cx.default_global::<Digest>().found.entry(text.to_string()).or_default() += new;
}

/// The notification's title and body, and the search it opens.
pub fn words(found: &BTreeMap<String, u64>) -> Option<(String, String, String)> {
    let mut ranked: Vec<(&String, &u64)> = found.iter().filter(|(_, n)| **n > 0).collect();
    ranked.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let top = ranked.first()?.0.clone();
    let total: u64 = ranked.iter().map(|(_, n)| **n).sum();
    let searches = ranked.len();
    let title = format!("{total} new {} for {searches} saved {}", noun(total as usize, "post", "posts"), noun(searches, "search", "searches"));
    let named: Vec<String> = ranked.iter().take(4).map(|(text, n)| format!("“{text}” {n}")).collect();
    let more = searches.saturating_sub(4);
    let body = if more > 0 {
        format!("{}, and {more} more. Click for “{top}”.", named.join(", "))
    } else {
        format!("{}. Click for “{top}”.", named.join(", "))
    };
    Some((title, body, top))
}

fn tick(cx: &mut App) {
    let today = crate::util::time::day(hn_cache::now());
    let hour = jiff::Timestamp::from_second(hn_cache::now()).map_or(0, |t| t.to_zoned_datetime(jiff::tz::TimeZone::system()).hour());
    if !on(cx) || crate::demo::get(cx).is_some() || hour < FROM || cx.global::<Digest>().told == today {
        return;
    }
    let digest = cx.global_mut::<Digest>();
    let Some((title, body, top)) = words(&digest.found) else { return };
    (digest.told, digest.top) = (today.clone(), Some(top));
    digest.found.clear();
    if let Err(err) = AppState::hub(cx).store().set_setting(TOLD, &today) {
        log::warn!("could not save the saved-search digest day: {err}");
    }
    let note = SystemNotification { tag: TAG.into(), title: title.into(), body: body.into(), actions: Vec::new() };
    crate::state::quiet::show(note, ("saved-search digest", "saved-search digests"), cx);
}

/// Clicking the digest: run the search that found the most.
pub fn open(tag: &str, cx: &mut App) -> bool {
    if tag != TAG {
        return false;
    }
    if let Some(text) = cx.try_global::<Digest>().and_then(|d| d.top.clone()) {
        super::saved_searches::opened(&text, cx);
        crate::panels::titlebar::ask(text, cx);
    }
    true
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_the_busiest_searches_first() {
        let found = [("sqlite wal", 2), ("rust", 9), ("zig", 0)].map(|(t, n)| (t.to_string(), n)).into_iter().collect();
        let (title, body, top) = super::words(&found).unwrap();
        assert_eq!(title, "11 new posts for 2 saved searches");
        assert_eq!(body, "“rust” 9, “sqlite wal” 2. Click for “rust”.");
        assert_eq!(top, "rust");
        assert!(super::words(&Default::default()).is_none());
    }
}
