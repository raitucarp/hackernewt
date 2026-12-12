//! Sites you keep scrolling past: each story a feed shows is noted under
//! its site (the latest 60 a site). A site with at least 12 shown and none
//! of them opened is offered on Settings > Mute & highlight as one to mute
//! for a week; "Not now" stops offering it. Kept in the cache's settings,
//! saved now and then.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Duration;

use gpui_kit::{App, AppContext as _};
use hn_api::{Item, ItemId};
use serde::{Deserialize, Serialize};

use super::{AppState, filters, reading};

const KEY: &str = "site_passes";
/// Stories kept a site.
const KEEP: usize = 60;
/// Stories shown, none opened, before a site is offered.
pub const ENOUGH: usize = 12;
/// Sites offered at once.
const OFFERED: usize = 3;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Passes {
    /// Site → stories shown, oldest first.
    sites: HashMap<String, Vec<ItemId>>,
    /// Sites you said not to offer again.
    declined: Vec<String>,
    #[serde(skip)]
    dirty: bool,
}

thread_local! {
    static PASSES: RefCell<Passes> = RefCell::new(Passes::default());
}

pub fn init(cx: &mut App) {
    let passes: Passes = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    PASSES.with(|p| *p.borrow_mut() = passes);
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(Duration::from_secs(60)).await;
            cx.update(save);
        }
    })
    .detach();
}

/// A feed is showing `story`: note it under its site, once.
pub fn shown(story: &Item) {
    let Some(site) = story.domain().filter(|d| !d.is_empty()) else { return };
    PASSES.with(|p| {
        let mut passes = p.borrow_mut();
        let kept = passes.sites.entry(site.to_lowercase()).or_default();
        if kept.contains(&story.id) {
            return;
        }
        kept.push(story.id);
        if kept.len() > KEEP {
            kept.remove(0);
        }
        passes.dirty = true;
    });
}

/// Sites with [`ENOUGH`] stories shown and none opened, most shown first,
/// leaving out `skip`.
pub fn ranked(sites: &HashMap<String, Vec<ItemId>>, opened: impl Fn(ItemId) -> bool, skip: impl Fn(&str) -> bool) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> =
        sites.iter().filter(|(site, ids)| ids.len() >= ENOUGH && !skip(site) && !ids.iter().any(|id| opened(*id))).map(|(site, ids)| (site.clone(), ids.len())).collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    out.truncate(OFFERED);
    out
}

/// The sites to offer, with how many of their stories you passed.
pub fn offers(cx: &App) -> Vec<(String, usize)> {
    let muted = &filters::lists(cx).mute.sites;
    PASSES.with(|p| {
        let passes = p.borrow();
        let skip = |site: &str| passes.declined.iter().any(|d| d == site) || muted.iter().any(|m| m.eq_ignore_ascii_case(site));
        ranked(&passes.sites, |id| reading::mark(id, cx).is_some(), skip)
    })
}

/// Stop offering `site`.
pub fn decline(site: &str, cx: &mut App) {
    PASSES.with(|p| {
        let mut passes = p.borrow_mut();
        passes.declined.push(site.to_lowercase());
        passes.dirty = true;
    });
    save(cx);
    cx.refresh_windows();
}

fn save(cx: &mut App) {
    if crate::demo::get(cx).is_some() {
        return;
    }
    let Some(json) = PASSES.with(|p| {
        let mut passes = p.borrow_mut();
        std::mem::take(&mut passes.dirty).then(|| serde_json::to_value(&*passes).ok()).flatten()
    }) else {
        return;
    };
    let store = AppState::hub(cx).store().clone();
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &json) {
            log::warn!("could not save the sites you pass: {err}");
        }
    })
    .detach();
}

/// Demo mode: `"site_passes": { "growthloop.io": 21 }`, stories never opened.
pub fn set_demo(app: &serde_json::Value, _: &mut App) {
    let Some(given) = app.get("site_passes").and_then(|v| v.as_object()) else { return };
    let sites = given.iter().enumerate().map(|(ix, (site, n))| (site.clone(), (0..n.as_u64().unwrap_or(0)).map(|i| 9_000_000 + ix as u64 * 1000 + i).collect())).collect();
    PASSES.with(|p| *p.borrow_mut() = Passes { sites, ..Passes::default() });
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    #[test]
    fn offers_sites_passed_often_and_never_opened() {
        let sites: HashMap<String, Vec<u64>> =
            [("a.com", 1..=20), ("b.com", 30..=44), ("c.com", 50..=55), ("d.com", 60..=80)].map(|(s, r)| (s.to_string(), r.collect())).into_iter().collect();
        let got = super::ranked(&sites, |id| id == 70, |site| site == "b.com");
        assert_eq!(got, [("a.com".to_string(), 20)]);
    }
}
