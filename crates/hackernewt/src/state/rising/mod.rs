//! Rising alerts: a system notification when a story climbs fast while
//! HackerNewt is in the background. Every couple of minutes the stories
//! whose score moved in the last hour are measured the way the Rising page
//! ranks them (only gains HackerNewt saw, see [`Trend::rise`]); one past
//! the chosen gain is announced once. Stories already climbing when the
//! checks start (at launch, or when alerts are switched on) are not.
//! The same check counts the stories past the chosen gain for the Rising
//! row in the left panel, whether alerts are on or not.

pub mod alerts;

use std::collections::HashMap;
use std::time::Duration;

use gpui_kit::{App, BorrowAppContext as _, Global};
use hn_api::{Item, ItemId};
use hn_cache::Sample;

use crate::state::{AppState, prefs};
use crate::ui::trend::{HOUR, Trend};

/// How often the score history is checked.
const EVERY: Duration = Duration::from_secs(120);
/// Stories whose score moved lately, read from the cache to measure.
const CANDIDATES: usize = 400;
/// The gains (points in an hour) Settings offers.
pub const GAINS: [i64; 4] = [25, 50, 100, 200];
/// An announced story isn't announced again for this long.
const QUIET_SECS: i64 = 12 * HOUR;

/// Stories announced lately, whether the first check has run, and how
/// many stories the last check found climbing fast.
#[derive(Debug, Default)]
pub struct Announced {
    at: HashMap<ItemId, i64>,
    seeded: bool,
    climbing: usize,
}

/// How many stories gained at least the chosen points in the last hour,
/// as of the last check.
pub fn climbing(cx: &App) -> usize {
    cx.try_global::<Announced>().map_or(0, |a| a.climbing)
}

impl Global for Announced {}

/// Stories in `items` that gained at least `min` points in the hour
/// before `now`, with their gain, most first.
pub fn climbers(items: &[Item], histories: &HashMap<ItemId, Vec<Sample>>, now: i64, min: i64) -> Vec<(Item, i64)> {
    let mut found: Vec<(Item, i64)> = items
        .iter()
        .filter(|item| item.is_visible())
        .filter_map(|item| {
            let gain = Trend::of(item, histories.get(&item.id)?)?.rise(HOUR, now)?;
            (gain >= min).then(|| (item.clone(), gain))
        })
        .collect();
    found.sort_by_key(|(item, gain)| std::cmp::Reverse((*gain, item.id)));
    found
}

impl Announced {
    /// Which of `found` to announce now. The first check only notes what is
    /// already climbing; in front nothing is announced or noted, so a story
    /// still climbing when HackerNewt goes to the background is announced then.
    fn pick(&mut self, found: Vec<(Item, i64)>, now: i64, background: bool) -> Vec<(Item, i64)> {
        self.at.retain(|_, at| now - *at < QUIET_SECS);
        let first = !std::mem::replace(&mut self.seeded, true);
        let fresh: Vec<(Item, i64)> = found.into_iter().filter(|(item, _)| !self.at.contains_key(&item.id)).collect();
        if !first && !background {
            return Vec::new();
        }
        for (item, _) in &fresh {
            self.at.insert(item.id, now);
        }
        if first { Vec::new() } else { fresh }
    }
}

pub fn init(cx: &mut App) {
    cx.set_global(Announced::default());
    // A new gain counts again at once, so the Rising row follows the setting.
    let mut gain = prefs::get(cx).rising_gain;
    cx.observe_global::<prefs::Prefs>(move |cx| {
        if std::mem::replace(&mut gain, prefs::get(cx).rising_gain) != gain {
            check(cx);
        }
    })
    .detach();
    cx.spawn(async move |cx| {
        loop {
            cx.update(check);
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// Measure again now, e.g. once the demo has written its score history.
pub fn check(cx: &mut App) {
    let (on, min) = (prefs::get(cx).notify_rising, prefs::get(cx).rising_gain);
    if !on {
        cx.global_mut::<Announced>().seeded = false;
    }
    let hub = AppState::hub(cx).clone();
    cx.spawn(async move |cx| {
        let now = hn_cache::now();
        let ids = hub.active_since(now - HOUR, CANDIDATES).await;
        let items = hub.cached_items(ids.clone()).await;
        let histories = hub.histories(ids).await;
        let found = climbers(&items, &histories, now, min);
        cx.update(|cx| {
            let background = cx.active_window().is_none();
            let found: Vec<(Item, i64)> = found.into_iter().filter(|(item, _)| !crate::state::filters::muted(item, cx)).collect();
            let news = cx.update_global::<Announced, _>(|seen, _| {
                seen.climbing = found.len();
                if on { seen.pick(found, now, background) } else { Vec::new() }
            });
            alerts::announce(&news, cx);
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use hn_api::ItemKind;

    fn story(id: ItemId, time: i64) -> Item {
        Item { id, kind: ItemKind::Story, time, title: Some(format!("Story {id}")), ..Item::default() }
    }

    fn s(at: i64, score: i64) -> Sample {
        Sample { at, score, comments: 0 }
    }

    #[test]
    fn measures_only_known_gains_past_the_mark() {
        let now = 20_000;
        let items = [story(1, now - 1800), story(2, 0), story(3, 1000)];
        let histories = HashMap::from([
            (1, vec![s(now - 60, 81)]),                 // posted 30 min ago: +80, known
            (2, vec![s(now - 7200, 100), s(now, 160)]), // watched 2 h: +30 in the last hour
            (3, vec![s(now - 600, 900)]),               // first seen 10 min ago: only a guess
        ]);
        let found = climbers(&items, &histories, now, 25);
        assert_eq!(found.iter().map(|(i, g)| (i.id, *g)).collect::<Vec<_>>(), [(1, 80), (2, 30)]);
        assert_eq!(climbers(&items, &histories, now, 50).len(), 1);
    }

    #[test]
    fn announces_once_and_never_on_the_first_check() {
        let mut seen = Announced::default();
        let up = |ids: &[ItemId]| ids.iter().map(|id| (story(*id, 0), 60)).collect::<Vec<_>>();
        assert!(seen.pick(up(&[1]), 100, true).is_empty(), "already climbing at start");
        assert!(seen.pick(up(&[1, 2]), 200, false).is_empty(), "in front: nothing");
        let news = seen.pick(up(&[1, 2]), 300, true);
        assert_eq!(news.iter().map(|(i, _)| i.id).collect::<Vec<_>>(), [2]);
        assert!(seen.pick(up(&[1, 2]), 400, true).is_empty(), "once");
        assert_eq!(seen.pick(up(&[2]), 400 + QUIET_SECS, true).len(), 1, "again after the quiet spell");
    }
}
