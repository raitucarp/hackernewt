//! Reading mode's articles: the readable text of story links, fetched when
//! asked for and kept for this session. A saved story's article is also
//! kept in the cache, so it reads offline (see [`keep`]). Views observe the
//! global to redraw as an article arrives.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use gpui_kit::{App, AppContext as _, Global};
use hn_api::article::Article;
use hn_api::{Item, ItemId};

use super::{AppState, collections};

#[derive(Debug, Clone)]
pub enum Status {
    Loading,
    Ready(Arc<Article>),
    /// Not readable here (logged): open it in the browser instead.
    Failed,
}

impl Status {
    /// A number that changes with the status, for re-measuring rows.
    pub fn stage(&self) -> usize {
        match self {
            Status::Loading => 1,
            Status::Ready(_) => 2,
            Status::Failed => 3,
        }
    }
}

#[derive(Default)]
pub struct Articles {
    by_url: HashMap<String, Status>,
    /// Saved stories whose article is on its way, by URL.
    keeping: HashMap<String, ItemId>,
}

impl Global for Articles {}

/// Files and sites whose pages are not articles.
const SKIP_ENDS: &[&str] = &[".pdf", ".png", ".jpg", ".jpeg", ".gif", ".mp4", ".mp3", ".zip"];
const SKIP_HOSTS: &[&str] = &["youtube.com", "youtu.be", "vimeo.com", "twitter.com", "x.com"];

/// The link reading mode can try for `item`: stories with an http(s) link
/// that is not a file or a video.
pub fn readable(item: &Item) -> Option<&str> {
    let url = item.url.as_deref().filter(|u| u.starts_with("http"))?;
    let path = url.split(['?', '#']).next().unwrap_or(url).to_ascii_lowercase();
    if SKIP_ENDS.iter().any(|end| path.ends_with(end)) {
        return None;
    }
    let host = item.domain().unwrap_or_default();
    if SKIP_HOSTS.iter().any(|h| host == *h || host.ends_with(&format!(".{h}"))) {
        return None;
    }
    Some(url)
}

pub fn status(url: &str, cx: &App) -> Option<Status> {
    cx.try_global::<Articles>().and_then(|a| a.by_url.get(url).cloned())
}

fn set(url: String, status: Status, cx: &mut App) {
    let articles = cx.default_global::<Articles>();
    let story = if matches!(status, Status::Loading) { None } else { articles.keeping.remove(&url) };
    if let (Some(story), Status::Ready(article)) = (story, &status) {
        store(story, url.clone(), article.clone(), cx);
    }
    if let Status::Ready(article) = &status {
        super::site_time::note(&url, article.minutes(), cx);
    }
    cx.default_global::<Articles>().by_url.insert(url, status);
    cx.refresh_windows();
}

/// Keep the article of `item`, just saved, in the cache: now if it was
/// read already, or once it arrives.
pub fn keep(item: &Item, cx: &mut App) {
    let Some(url) = readable(item).map(str::to_string) else { return };
    if let Some(Status::Ready(article)) = status(&url, cx) {
        return store(item.id, url, article, cx);
    }
    cx.default_global::<Articles>().keeping.insert(url.clone(), item.id);
    ensure(&url, true, cx);
}

fn store(story: ItemId, url: String, article: Arc<Article>, cx: &mut App) {
    if !collections::contains(story, cx) {
        return;
    }
    let store = AppState::hub(cx).store().clone();
    cx.background_spawn(async move {
        if let Err(err) = store.keep_article(story, &url, &article) {
            log::warn!("could not keep the article of {story}: {err}");
        }
    })
    .detach();
}

/// Drop the kept articles of stories no longer in any collection, nor in
/// the last morning download.
pub fn tidy(cx: &mut App) {
    let mut saved: HashSet<ItemId> = collections::library(cx).all().iter().map(|b| b.id).collect();
    saved.extend(super::morning::kept(cx));
    let store = AppState::hub(cx).store().clone();
    cx.background_spawn(async move {
        match store.drop_articles(|id| saved.contains(&id)) {
            Ok(0) => {}
            Ok(n) => log::debug!("dropped {n} kept articles"),
            Err(err) => log::warn!("could not drop kept articles: {err}"),
        }
    })
    .detach();
}

/// Fetch the article at `url` unless it is here or on its way. A failed
/// one is tried again only when `retry` is set: views ensure on every sync,
/// and the failure itself would start the next try.
pub fn ensure(url: &str, retry: bool, cx: &mut App) {
    match status(url, cx) {
        Some(Status::Loading | Status::Ready(_)) => return,
        Some(Status::Failed) if !retry => return,
        _ => {}
    }
    set(url.to_string(), Status::Loading, cx);
    let (task, url) = (AppState::hub(cx).article(url.to_string()), url.to_string());
    cx.spawn(async move |cx| {
        let result = task.await;
        cx.update(|cx| {
            let status = match result {
                Ok(article) => Status::Ready(Arc::new(article)),
                Err(err) => {
                    log::info!("reading mode {url}: {err}");
                    Status::Failed
                }
            };
            set(url, status, cx);
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(url: &str) -> Item {
        Item { url: Some(url.into()), ..Item::default() }
    }

    #[test]
    fn skips_files_and_videos() {
        assert!(readable(&story("https://a.dev/post")).is_some());
        assert!(readable(&story("https://a.dev/paper.PDF")).is_none());
        assert!(readable(&story("https://www.youtube.com/watch?v=1")).is_none());
        assert!(readable(&Item::default()).is_none());
    }
}
