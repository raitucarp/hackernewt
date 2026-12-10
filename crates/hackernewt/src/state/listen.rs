//! Listen to Read later: the queue read aloud, one story after another.
//! Each story is its title and site, then its article (fetched or kept,
//! waited for a little), or its own text, or just its title. Next skips to
//! the following story; Stop, or reading something else aloud, ends it.

use std::time::Duration;

use gpui_kit::{App, Global};
use hn_api::{Item, ItemId};

use super::{AppState, articles, collections, read_later};
use crate::util::speech;

/// How long a story's article is waited for before reading its title alone.
const ARTICLE_WAIT: Duration = Duration::from_secs(15);
const POLL: Duration = Duration::from_millis(400);

#[derive(Default)]
pub struct Listening {
    /// The stories, in queue order, and the one being read.
    pub queue: Vec<ItemId>,
    pub at: usize,
    /// Bumped by every start and stop, so an old run knows to end.
    run: u64,
}

impl Global for Listening {}

/// The story being read and its place, e.g. `(id, 2, 5)`.
pub fn now(cx: &App) -> Option<(ItemId, usize, usize)> {
    let l = cx.try_global::<Listening>()?;
    l.queue.get(l.at).map(|id| (*id, l.at + 1, l.queue.len()))
}

fn key(id: ItemId) -> String {
    format!("listen:{id}")
}

/// Read the Read later queue aloud from its first story.
pub fn start(cx: &mut App) {
    let queue: Vec<ItemId> = collections::library(cx).get(read_later::ID).map(|c| c.items.iter().map(|b| b.id).collect()).unwrap_or_default();
    if queue.is_empty() {
        return;
    }
    AppState::items(cx).update(cx, |store, cx| store.ensure(queue.clone(), cx));
    let run = cx.try_global::<Listening>().map_or(0, |l| l.run) + 1;
    cx.set_global(Listening { queue, at: 0, run });
    drive(run, cx);
}

/// Stop listening.
pub fn stop(cx: &mut App) {
    let run = cx.try_global::<Listening>().map_or(0, |l| l.run) + 1;
    cx.set_global(Listening { run, ..Default::default() });
    speech::stop(cx);
}

/// Skip to the next story.
pub fn next(cx: &mut App) {
    // The run sees the voice end and moves on.
    speech::stop(cx);
}

fn current(run: u64, cx: &App) -> Option<ItemId> {
    let l = cx.try_global::<Listening>().filter(|l| l.run == run)?;
    l.queue.get(l.at).copied()
}

/// What to say for `item`: where it is in the queue, its title and site,
/// then its article or text.
fn script(item: &Item, place: (usize, usize), cx: &App) -> String {
    let mut text = format!("Story {} of {}. {}.", place.0, place.1, item.title());
    if let Some(site) = item.domain() {
        text += &format!(" From {site}.");
    }
    let article = articles::readable(item).and_then(|url| match articles::status(url, cx) {
        Some(articles::Status::Ready(article)) => Some(speech::article_text(&article)),
        _ => None,
    });
    match (article, item.text.as_deref()) {
        (Some(article), _) => text + "\n\n" + &article,
        (None, Some(body)) => text + "\n\n" + &crate::util::html::plain(body),
        (None, None) => text,
    }
}

fn drive(run: u64, cx: &mut App) {
    cx.spawn(async move |cx| {
        while let Some(id) = cx.update(|cx| current(run, cx)) {
            // The story and its article, waited for a little.
            let mut waited = Duration::ZERO;
            let item = loop {
                let ready = cx.update(|cx| {
                    let item = AppState::items(cx).read(cx).get(id).cloned()?;
                    let Some(url) = articles::readable(&item).map(String::from) else { return Some(item) };
                    match articles::status(&url, cx) {
                        None => articles::ensure(&url, false, cx),
                        Some(articles::Status::Loading) => {}
                        Some(_) => return Some(item),
                    }
                    None
                });
                match ready {
                    Some(item) => break Some(item),
                    None if waited >= ARTICLE_WAIT => break cx.update(|cx| AppState::items(cx).read(cx).get(id).cloned()),
                    None => {}
                }
                cx.background_executor().timer(POLL).await;
                waited += POLL;
            };
            let spoke = cx.update(|cx| {
                if current(run, cx) != Some(id) {
                    return false;
                }
                let Some(item) = item else { return true };
                let place = now(cx).map_or((1, 1), |(_, at, of)| (at, of));
                speech::speak(key(id), &script(&item, place, cx), cx);
                true
            });
            if !spoke {
                return;
            }
            // Until the voice ends: on to the next, unless stopped meanwhile
            // or something else is being read aloud now.
            loop {
                cx.background_executor().timer(POLL).await;
                let state = cx.update(|cx| (current(run, cx) == Some(id), speech::current(cx)));
                match state {
                    (false, _) => return,
                    (true, Some(now)) if now.as_ref() == key(id) => {}
                    (true, Some(_)) => {
                        cx.update(stop);
                        return;
                    }
                    (true, None) => break,
                }
            }
            cx.update(|cx| {
                let l = cx.default_global::<Listening>();
                if l.run == run {
                    l.at += 1;
                    if l.at >= l.queue.len() {
                        *l = Listening { run: l.run, ..Default::default() };
                    }
                }
                cx.refresh_windows();
            });
        }
    })
    .detach();
}
