//! The Revisit digest: on Monday mornings, once a week, a system
//! notification brings back three passages from your highlights, a week
//! old or more (the ones Revisit would pick, see `revisit`); clicking it
//! opens Highlights. A switch under Account turns it off; both the switch
//! and the week last sent are kept in the cache's settings.

use std::time::Duration;

use gpui_kit::{App, Global, SystemNotification};

use super::highlights::{self, Highlight};
use super::{AppState, Route, revisit};

const ON: &str = "revisit_digest";
const SENT: &str = "revisit_digest.sent";
const TAG: &str = "revisit-digest";
/// The hour on Monday from which it may go out.
const MORNING: i8 = 9;
const EVERY: Duration = Duration::from_secs(15 * 60);
/// Longest a passage runs in the notification.
const SHORT: usize = 90;

struct Digest(bool);

impl Global for Digest {}

pub fn init(cx: &mut App) {
    let on = AppState::hub(cx).store().setting(ON).unwrap_or(true);
    cx.set_global(Digest(on));
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(EVERY).await;
            cx.update(tick);
        }
    })
    .detach();
}

/// Whether the digest goes out.
pub fn on(cx: &App) -> bool {
    cx.try_global::<Digest>().is_none_or(|d| d.0)
}

pub fn set_on(on: bool, cx: &mut App) {
    cx.set_global(Digest(on));
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(ON, &on)
    {
        log::warn!("could not save the Revisit digest switch: {err}");
    }
    cx.refresh_windows();
}

/// Where clicking it goes.
pub fn route(tag: &str) -> Option<Route> {
    (tag == TAG).then_some(Route::Highlights)
}

/// Up to three passages for the week of `now`, each once.
pub fn three(all: &[Highlight], now: i64) -> Vec<&Highlight> {
    let mut picked: Vec<usize> = Vec::new();
    for skip in 0..3 {
        if let Some(ix) = revisit::pick(all, now, skip).filter(|ix| !picked.contains(ix)) {
            picked.push(ix);
        }
    }
    picked.into_iter().map(|ix| &all[ix]).collect()
}

/// The notification's text: a line a passage, shortened.
pub fn body(passages: &[&Highlight]) -> String {
    let short = |q: &str| match q.char_indices().nth(SHORT) {
        Some((at, _)) => format!("{}…", q[..at].trim_end()),
        None => q.to_string(),
    };
    passages.iter().map(|h| format!("“{}” — {}", short(&h.quote), h.by)).collect::<Vec<_>>().join("\n")
}

fn tick(cx: &mut App) {
    let at = jiff::ZonedDateTime::now();
    let week = format!("{}-W{:02}", at.date().iso_week_date().year(), at.date().iso_week_date().week());
    let sent: Option<String> = AppState::hub(cx).store().setting(SENT);
    let monday = at.weekday() == jiff::civil::Weekday::Monday && at.hour() >= MORNING;
    if crate::demo::get(cx).is_some() || !on(cx) || !monday || sent.as_deref() == Some(&week) {
        return;
    }
    let all = highlights::list(cx).to_vec();
    let passages = three(&all, hn_cache::now());
    if passages.is_empty() {
        return;
    }
    if let Err(err) = AppState::hub(cx).store().set_setting(SENT, &week) {
        log::warn!("could not note the Revisit digest: {err}");
    }
    let title = match passages.len() {
        1 => "A passage to revisit".to_string(),
        n => format!("{} passages to revisit", ["", "", "Two", "Three"][n]),
    };
    let note = SystemNotification { tag: TAG.into(), title: title.into(), body: body(&passages).into(), actions: Vec::new() };
    crate::state::quiet::show(note, ("Revisit digest", "Revisit digests"), cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 86_400;

    fn kept(id: u64, days_ago: i64, quote: &str, now: i64) -> Highlight {
        Highlight { id, item: 1, by: "ana".into(), title: "t".into(), quote: quote.into(), note: String::new(), added: now - days_ago * DAY, article: false, tags: Vec::new() }
    }

    #[test]
    fn picks_three_older_passages_once_each() {
        let now = 1_796_904_000;
        let all = [kept(1, 1, "new", now), kept(2, 10, "a", now), kept(3, 20, "b", now), kept(4, 30, "c", now), kept(5, 40, "d", now)];
        let picked = three(&all, now);
        assert_eq!(picked.len(), 3);
        assert!(picked.iter().all(|h| h.id != 1));
        assert_eq!(three(&all[..2], now).len(), 1);
        let long = kept(6, 9, &"word ".repeat(40), now);
        assert!(body(&[&long]).ends_with("…” — ana"));
    }
}
