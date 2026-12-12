//! Mutes that end: "Mute for a week" in a post's menu adds a mute with an
//! end, kept beside the lists in `filters.json`. When its time comes the
//! rule goes by itself (checked at start and every ten minutes), and
//! Settings → Mute & highlight says how long each one has left.

use std::time::Duration;

use gpui_kit::App;

use super::{Filters, Kind, Lists, change, clean};

/// "For a week".
pub const WEEK: i64 = 7 * 86_400;
const EVERY: Duration = Duration::from_secs(600);

/// How a rule is named in the list of ends: `Site:tidepool.dev`.
pub fn key(kind: Kind, value: &str) -> String {
    format!("{kind:?}:{value}")
}

fn parse(key: &str) -> Option<(Kind, &str)> {
    let (kind, value) = key.split_once(':')?;
    Some((Kind::ALL.into_iter().find(|k| format!("{k:?}") == kind)?, value))
}

/// Mute what was typed for `secs`, which `phrase` names ("for a week",
/// "until this evening"). Returns the message to show.
pub fn add_for(kind: Kind, text: &str, secs: i64, phrase: &str, cx: &mut App) -> Option<String> {
    let value = clean(kind, text)?;
    let shown = if kind == Kind::Person { format!("@{value}") } else { value.clone() };
    let until = hn_cache::now() + secs;
    let added = change(cx, |lists| {
        let added = lists.mute.add(kind, value.clone());
        if added {
            lists.until.insert(key(kind, &value), until);
        }
        added
    });
    Some(if added { format!("Muted {shown} {phrase}") } else { format!("{shown} is already muted") })
}

/// When the mute on `value` ends, if it does.
pub fn ends(kind: Kind, value: &str, cx: &App) -> Option<i64> {
    cx.try_global::<Filters>()?.lists.until.get(&key(kind, value)).copied()
}

/// Every mute with an end: its kind, value and end, soonest first.
pub fn timed(cx: &App) -> Vec<(Kind, String, i64)> {
    let Some(state) = cx.try_global::<Filters>() else { return Vec::new() };
    let mut all: Vec<(Kind, String, i64)> = state.lists.until.iter().filter_map(|(k, until)| parse(k).map(|(kind, value)| (kind, value.to_string(), *until))).collect();
    all.sort_by_key(|(.., until)| *until);
    all
}

/// Demo mode: `"mute_until": {"Person:name": hours}` ends mutes already in
/// the lists.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(ends) = app.get("mute_until").and_then(|v| v.as_object()) else { return };
    let now = hn_cache::now();
    let ends: Vec<(String, i64)> = ends.iter().filter_map(|(k, h)| Some((k.clone(), now + (h.as_f64()? * 3600.) as i64))).collect();
    change(cx, |lists| {
        lists.until.extend(ends);
        true
    });
}

/// What's left of a mute ending at `until`: `3 days left`.
pub fn left(until: i64, now: i64) -> String {
    match ((until - now).max(0) + 86_399) / 86_400 {
        0 | 1 => "ends within a day".into(),
        n => format!("{n} days left"),
    }
}

/// Drop the rules whose time is up; true if any went.
fn expire(lists: &mut Lists, now: i64) -> bool {
    let done: Vec<String> = lists.until.iter().filter(|(_, until)| **until <= now).map(|(k, _)| k.clone()).collect();
    for k in &done {
        if let Some((kind, value)) = parse(k) {
            lists.mute.remove(kind, value);
        }
        lists.until.remove(k);
    }
    !done.is_empty()
}

/// Let ended mutes go now and every ten minutes.
pub fn start(cx: &mut App) {
    change(cx, |lists| expire(lists, hn_cache::now()));
    if crate::demo::get(cx).is_some() {
        return;
    }
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(EVERY).await;
            cx.update(|cx| change(cx, |lists| expire(lists, hn_cache::now())));
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ended_mutes_go() {
        let mut lists = Lists::default();
        lists.mute.add(Kind::Site, "tidepool.dev".into());
        lists.mute.add(Kind::Person, "rhea_m".into());
        lists.until.insert(key(Kind::Site, "tidepool.dev"), 100);
        lists.until.insert(key(Kind::Person, "rhea_m"), 900);
        assert!(expire(&mut lists, 500));
        assert!(lists.mute.sites.is_empty() && lists.mute.people == ["rhea_m"]);
        assert!(!expire(&mut lists, 600));
        assert_eq!([left(500 + 3 * 86_400, 500), left(600, 500)], ["3 days left", "ends within a day"]);
    }
}
