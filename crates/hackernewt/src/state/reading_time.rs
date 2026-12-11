//! Reading-time estimates: minutes for a story's article, from the article
//! read this session or the words its link preview counted, and for a long
//! thread, from how many comments it holds.

use gpui_kit::App;
use hn_api::Item;

use super::{AppState, articles};

/// Words read a minute, as `Article::minutes` counts.
const PACE: usize = 230;
/// Words in a typical comment.
const COMMENT_WORDS: usize = 45;
/// Threads shorter than this many minutes get no estimate.
const LONG_THREAD: usize = 10;

/// Minutes to read `item`'s article, when known.
pub fn article(item: &Item, cx: &App) -> Option<usize> {
    let url = articles::readable(item)?;
    if let Some(articles::Status::Ready(article)) = articles::status(url, cx) {
        return Some(article.minutes());
    }
    let words = AppState::previews(cx).read(cx).card(url)?.preview.words?;
    Some(minutes(words))
}

/// Minutes to read `words`, at least one.
pub fn minutes(words: usize) -> usize {
    words.div_ceil(PACE).max(1)
}

/// What a story's site usually takes, when its own article isn't measured:
/// (minutes, site, articles counted).
pub fn typical(item: &Item, cx: &App) -> Option<(usize, String, usize)> {
    if article(item, cx).is_some() {
        return None;
    }
    let site = item.domain()?;
    let (minutes, n) = super::site_time::typical(&site, cx)?;
    Some((minutes, site, n))
}

/// Minutes to read a story: its article, or its own text for an Ask HN.
pub fn story(item: &Item, cx: &App) -> Option<usize> {
    article(item, cx).or_else(|| {
        let words = crate::util::html::plain(item.text.as_deref().filter(|t| !t.is_empty())?).split_whitespace().count();
        Some(words.div_ceil(PACE).max(1))
    })
}

/// Minutes to read the story and every comment under it, about.
pub fn with_comments(item: &Item, cx: &App) -> usize {
    let comments = usize::try_from(item.descendants).unwrap_or_default() * COMMENT_WORDS;
    story(item, cx).unwrap_or_default() + comments.div_ceil(PACE)
}

/// Minutes to read every comment of a long thread, about.
pub fn thread(item: &Item) -> Option<usize> {
    thread_minutes(usize::try_from(item.descendants).ok()?)
}

fn thread_minutes(comments: usize) -> Option<usize> {
    let minutes = (comments * COMMENT_WORDS).div_ceil(PACE);
    (minutes >= LONG_THREAD).then_some(minutes)
}

/// "6 min read".
pub fn label(minutes: usize) -> String {
    format!("{minutes} min read")
}

/// "about 25 min of comments", or "about 1 h 10 min of comments".
pub fn thread_label(minutes: usize) -> String {
    let span = if minutes >= 60 {
        format!("{} h {} min", minutes / 60, minutes % 60)
    } else {
        format!("{minutes} min")
    };
    format!("about {span} of comments")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_threads_only() {
        assert_eq!(thread_minutes(20), None);
        assert_eq!(thread_minutes(60), Some(12));
        assert_eq!(thread_label(70), "about 1 h 10 min of comments");
        assert_eq!(label(6), "6 min read");
    }
}
