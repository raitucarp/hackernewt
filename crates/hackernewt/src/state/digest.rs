//! The daily digest: the day's top stories you haven't opened, from the
//! front page and Best. The Digest page shows them any time; at the hour
//! you choose (Settings, Account) a system notification says how many
//! there are, once a day, and clicking it opens the page. Quiet hours
//! hold it like any other notification.

use std::future::Future;
use std::time::Duration;

use gpui_kit::{App, AppContext as _, SystemNotification};
use hn_api::{Item, ItemId, StoryList};

use super::{AppState, Route, filters, prefs, reading};

/// Stories older than this aren't today's.
pub const DAY: i64 = 86_400;
/// Stories the digest holds at most.
pub const MOST: usize = 20;
/// Ids read from each list.
const FROM_EACH: usize = 150;
/// How often the clock is checked.
const EVERY: Duration = Duration::from_secs(300);
/// The day the last digest went out, as `2026-12-10`.
const SENT_KEY: &str = "digest.sent";
const TAG: &str = "digest";

/// The ids to choose from: the front page, then Best's that aren't on it.
pub fn candidates(cx: &App) -> impl Future<Output = Vec<ItemId>> + use<> {
    let hub = AppState::hub(cx).clone();
    let (top, best) = (hub.list(StoryList::Top), hub.list(StoryList::Best));
    async move {
        let mut ids: Vec<ItemId> = top.await.into_iter().take(FROM_EACH).collect();
        for id in best.await.into_iter().take(FROM_EACH) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    }
}

/// Of `items`, the stories of the last day you haven't opened and your
/// filters show, most points first.
pub fn pick<'a>(items: impl IntoIterator<Item = &'a Item>, now: i64, cx: &App) -> Vec<ItemId> {
    let mut found: Vec<(i64, ItemId)> = items
        .into_iter()
        .filter(|item| item.title.is_some() && item.is_visible() && now - item.time <= DAY)
        .filter(|item| reading::mark(item.id, cx).is_none() && filters::shows(item, cx))
        .map(|item| (item.score, item.id))
        .collect();
    found.sort_by_key(|&(score, id)| std::cmp::Reverse((score, id)));
    found.into_iter().take(MOST).map(|(_, id)| id).collect()
}

/// Where clicking a notification with `tag` goes, if it is the digest's.
pub fn route(tag: &str) -> Option<Route> {
    (tag == TAG).then_some(Route::Digest)
}

fn today() -> String {
    jiff::ZonedDateTime::now().date().to_string()
}

/// Start checking the clock for the digest hour (not in the demo).
pub fn init(cx: &mut App) {
    if crate::demo::get(cx).is_some() {
        return;
    }
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(EVERY).await;
            let due = cx.update(|cx| {
                let hour = prefs::get(cx).digest_hour?;
                let sent: Option<String> = AppState::hub(cx).store().setting(SENT_KEY);
                (jiff::ZonedDateTime::now().hour() as u8 >= hour && sent.as_deref() != Some(&today())).then(|| candidates(cx))
            });
            if let Some(ids) = due {
                let ids = ids.await;
                let items = cx.update(|cx| AppState::hub(cx).items(ids)).await;
                cx.update(|cx| send(&items, cx));
            }
        }
    })
    .detach();
}

/// Notify about the stories in `items` you missed, and remember the day.
fn send(items: &[Item], cx: &mut App) {
    let store = AppState::hub(cx).store().clone();
    let day = today();
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(SENT_KEY, &day) {
            log::warn!("could not note the digest's day: {err}");
        }
    })
    .detach();
    let picked = pick(items, hn_cache::now(), cx);
    let Some(first) = picked.first().and_then(|id| items.iter().find(|i| i.id == *id)) else {
        log::info!("digest: nothing missed today");
        return;
    };
    log::info!("digest: {} stories you missed", picked.len());
    let note = SystemNotification {
        tag: TAG.into(),
        title: format!("Your daily digest: {} top stories you missed", picked.len()).into(),
        body: format!("Top: {} ({} points)", first.title(), first.score).into(),
        actions: Vec::new(),
    };
    crate::state::quiet::show(note, ("digest", "digests"), cx);
}
