//! The morning download: once a day, at an hour you choose (or on Download
//! now), the front page's top stories are fetched with their whole threads
//! and their articles, so they read without a connection later — on a
//! train, say. The articles are kept until the next download replaces
//! them; the threads stay in the cache like anything read. Then Read later
//! can go to the e-reader folder as a book (see `morning_book`).

use std::collections::HashSet;
use std::time::Duration;

use gpui_kit::{App, Global};
use hn_api::{ItemId, StoryList};
use serde::{Deserialize, Serialize};

use super::{AppState, prefs};

/// Stories downloaded, from the top of the front page.
pub const STORIES: usize = 30;
const KEY: &str = "morning";
const EVERY: Duration = Duration::from_secs(5 * 60);

/// What the last download brought.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Last {
    pub at: i64,
    /// The day it ran, on this computer's calendar ("2026-12-10").
    pub day: String,
    pub stories: Vec<ItemId>,
    pub items: usize,
    pub articles: usize,
}

#[derive(Default)]
pub struct Morning {
    pub last: Option<Last>,
    /// While downloading: stories done, and how many in all.
    pub busy: Option<(usize, usize)>,
}

impl Global for Morning {}

pub fn get(cx: &App) -> &Morning {
    cx.global::<Morning>()
}

/// The stories whose articles the last download keeps.
pub fn kept(cx: &App) -> HashSet<ItemId> {
    cx.try_global::<Morning>().and_then(|m| m.last.as_ref()).map(|l| l.stories.iter().copied().collect()).unwrap_or_default()
}

fn today() -> String {
    jiff::ZonedDateTime::now().date().to_string()
}

pub fn init(cx: &mut App) {
    let last: Option<Last> = AppState::hub(cx).store().setting(KEY);
    cx.set_global(Morning { last, busy: None });
    super::morning_book::init(cx);
    if crate::demo::get(cx).is_some() {
        return;
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(30)).await;
        loop {
            cx.update(|cx| {
                let Some(hour) = prefs::get(cx).offline_hour else { return };
                let done_today = get(cx).last.as_ref().is_some_and(|l| l.day == today());
                if !done_today && get(cx).busy.is_none() && jiff::ZonedDateTime::now().hour() as u8 >= hour {
                    download(cx);
                }
            });
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// Download the front page's top stories now, unless a download is running.
pub fn download(cx: &mut App) {
    if get(cx).busy.is_some() || crate::demo::get(cx).is_some() {
        return;
    }
    cx.global_mut::<Morning>().busy = Some((0, STORIES));
    cx.refresh_windows();
    let hub = AppState::hub(cx).clone();
    cx.spawn(async move |cx| {
        let ids: Vec<ItemId> = hub.list(StoryList::Top).await.into_iter().take(STORIES).collect();
        let stories = hub.items(ids.clone()).await;
        let total = stories.len();
        let (mut items, mut articles) = (0, 0);
        for (n, story) in stories.iter().enumerate() {
            items += hub.load_thread(story.id).await;
            if let Some(url) = super::articles::readable(story).map(str::to_string)
                && let Ok(article) = hub.article(url.clone()).await
            {
                match hub.store().keep_article(story.id, &url, &article) {
                    Ok(()) => articles += 1,
                    Err(err) => log::warn!("could not keep the article of {}: {err}", story.id),
                }
            }
            cx.update(|cx| {
                cx.global_mut::<Morning>().busy = Some((n + 1, total));
                cx.refresh_windows();
            });
        }
        let last = Last { at: hn_cache::now(), day: today(), stories: stories.iter().map(|s| s.id).collect(), items, articles };
        log::info!("morning download: {} stories, {items} items, {articles} articles", last.stories.len());
        cx.update(|cx| finish(last, cx));
    })
    .detach();
}

fn finish(last: Last, cx: &mut App) {
    if let Err(err) = AppState::hub(cx).store().set_setting(KEY, &last) {
        log::warn!("could not note the morning download: {err}");
    }
    let said =
        format!("Downloaded {} stories with {} comments and {} articles for offline reading", last.stories.len(), last.items.saturating_sub(last.stories.len()), last.articles);
    let morning = cx.global_mut::<Morning>();
    morning.busy = None;
    morning.last = Some(last);
    // Yesterday's articles go now that today's are here.
    super::articles::tidy(cx);
    super::morning_book::make(cx);
    if cx.active_window().is_some() {
        crate::ui::toast::show(said, None, cx);
    }
    cx.refresh_windows();
}

/// Demo mode: `"morning": { "hour", "ago": seconds, "stories", "items", "articles" }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(v) = app.get("morning") else { return };
    let num = |k: &str| v.get(k).and_then(serde_json::Value::as_u64).unwrap_or(0) as usize;
    let at = hn_cache::now() - num("ago") as i64;
    let stories = (0..num("stories")).map(|n| n as ItemId).collect();
    cx.set_global(Morning { last: Some(Last { at, day: today(), stories, items: num("items"), articles: num("articles") }), busy: None });
    if let Some(hour) = v.get("hour").and_then(serde_json::Value::as_u64) {
        prefs::update(cx, |p| p.offline_hour = Some(hour as u8));
    }
}
