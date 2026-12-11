//! How long a site's articles take to read: each time an article's length
//! becomes known (read in the reader, or counted by a link preview), its
//! minutes are noted under its site, the latest 20 articles a site. Once a
//! site has three, its typical time (the median) shows on its page, and
//! as an estimate on its stories whose own article isn't measured yet.
//! Kept in the cache's settings, saved now and then.

use std::collections::HashMap;
use std::time::Duration;

use gpui_kit::{App, AppContext as _, Global};

use super::AppState;

const KEY: &str = "site_time";
/// Articles kept a site, and needed before a site has a typical time.
const KEEP: usize = 20;
const ENOUGH: usize = 3;

#[derive(Default)]
struct SiteTime {
    /// Site → (article URL's checksum, minutes), oldest first.
    sites: HashMap<String, Vec<(u32, u16)>>,
    dirty: bool,
}

impl Global for SiteTime {}

pub fn init(cx: &mut App) {
    let sites = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(SiteTime { sites, dirty: false });
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(Duration::from_secs(30)).await;
            cx.update(save);
        }
    })
    .detach();
}

/// The site of `url`, as `Item::domain` names it.
fn site(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok()?;
    Some(parsed.host_str()?.trim_start_matches("www.").to_string())
}

/// `url`'s article takes `minutes`: note it under its site, once.
pub fn note(url: &str, minutes: usize, cx: &mut App) {
    let Some(site) = site(url).filter(|_| cx.has_global::<SiteTime>()) else { return };
    let key = crate::util::zip_store::crc32(url.as_bytes());
    let state = cx.global_mut::<SiteTime>();
    let kept = state.sites.entry(site).or_default();
    if kept.iter().any(|(k, _)| *k == key) {
        return;
    }
    kept.push((key, u16::try_from(minutes).unwrap_or(u16::MAX)));
    if kept.len() > KEEP {
        kept.remove(0);
    }
    state.dirty = true;
}

/// The median of `minutes`, if there are enough.
pub fn median(minutes: &[u16]) -> Option<usize> {
    if minutes.len() < ENOUGH {
        return None;
    }
    let mut sorted = minutes.to_vec();
    sorted.sort_unstable();
    Some(usize::from(sorted[sorted.len() / 2]).max(1))
}

/// `site`'s typical minutes and how many articles say so.
pub fn typical(site: &str, cx: &App) -> Option<(usize, usize)> {
    let kept = cx.try_global::<SiteTime>()?.sites.get(site)?;
    let minutes: Vec<u16> = kept.iter().map(|(_, m)| *m).collect();
    Some((median(&minutes)?, minutes.len()))
}

fn save(cx: &mut App) {
    if crate::demo::get(cx).is_some() || !cx.try_global::<SiteTime>().is_some_and(|s| s.dirty) {
        return;
    }
    let state = cx.global_mut::<SiteTime>();
    state.dirty = false;
    let (store, sites) = (AppState::hub(cx).store().clone(), cx.global::<SiteTime>().sites.clone());
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &sites) {
            log::warn!("could not save reading times by site: {err}");
        }
    })
    .detach();
}

/// Demo mode: `"site_time": {"site": [minutes, ...]}`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(map) = app.get("site_time").and_then(|v| v.as_object()) else { return };
    let sites = map
        .iter()
        .map(|(site, list)| {
            let minutes = list.as_array().map(|l| l.iter().enumerate().filter_map(|(n, m)| Some((n as u32, u16::try_from(m.as_u64()?).ok()?))).collect()).unwrap_or_default();
            (site.clone(), minutes)
        })
        .collect();
    cx.set_global(SiteTime { sites, dirty: false });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_three_and_takes_the_middle() {
        assert_eq!(median(&[4, 9]), None);
        assert_eq!(median(&[12, 3, 5]), Some(5));
        assert_eq!(median(&[0, 0, 0]), Some(1));
        assert_eq!(site("https://www.inkwell.press/a?b").as_deref(), Some("inkwell.press"));
    }
}
