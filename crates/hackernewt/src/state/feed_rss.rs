//! RSS for feeds of your own: "RSS file…" on a feed's page picks where to
//! write it, and from then on HackerNewt writes it again every 15 minutes
//! while it runs, so any feed reader that reads a local file (or a synced
//! folder) can subscribe to it. Each story links to its article (or its
//! thread) with its Hacker News thread as the comments.

use std::time::Duration;

use gpui_kit::App;
use hn_api::Item;
use jiff::Timestamp;

use super::AppState;
use super::custom_feeds::{self, Feed};

const EVERY: Duration = Duration::from_secs(15 * 60);
const HN: &str = "https://news.ycombinator.com";

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// RFC 822 date, in UTC, as RSS wants.
fn date(unix: i64) -> String {
    Timestamp::from_second(unix).map(|t| t.strftime("%a, %d %b %Y %H:%M:%S +0000").to_string()).unwrap_or_default()
}

/// `feed` as an RSS 2.0 document holding `items`, written at `now`.
pub fn render(feed: &Feed, items: &[Item], now: i64) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\">\n<channel>\n");
    out.push_str(&format!("  <title>{}</title>\n  <link>{HN}/</link>\n", escape(&feed.name)));
    out.push_str(&format!("  <description>{} (from HackerNewt)</description>\n", escape(&feed.summary())));
    out.push_str(&format!("  <lastBuildDate>{}</lastBuildDate>\n  <generator>HackerNewt</generator>\n", date(now)));
    for item in items {
        let thread = format!("{HN}/item?id={}", item.id);
        let link = item.url.clone().unwrap_or_else(|| thread.clone());
        let about = format!("{} points · {} comments · by {}", item.score, item.descendants.max(0), item.author());
        out.push_str("  <item>\n");
        out.push_str(&format!("    <title>{}</title>\n    <link>{}</link>\n", escape(item.title()), escape(&link)));
        out.push_str(&format!("    <comments>{thread}</comments>\n    <guid isPermaLink=\"true\">{thread}</guid>\n"));
        out.push_str(&format!("    <pubDate>{}</pubDate>\n    <description>{}</description>\n", date(item.time), escape(&about)));
        out.push_str("  </item>\n");
    }
    out.push_str("</channel>\n</rss>\n");
    out
}

/// Write `feed`'s file now, from its feed's current stories; `done` hears
/// how many stories went in, or the error.
pub fn write(feed: Feed, cx: &mut App, done: impl FnOnce(Result<usize, String>, &mut App) + 'static) {
    let Some(path) = feed.rss.clone() else { return };
    let (hub, list) = (AppState::hub(cx).clone(), AppState::hub(cx).list(feed.base));
    cx.spawn(async move |cx| {
        let ids = list.await;
        let items = hub.items(ids).await;
        cx.update(|cx| {
            let fits: Vec<Item> = items.into_iter().filter(|i| i.is_visible() && feed.matches(i) && super::filters::shows(i, cx)).take(50).collect();
            let result = std::fs::write(&path, render(&feed, &fits, hn_cache::now())).map(|()| fits.len()).map_err(|err| err.to_string());
            if let Err(err) = &result {
                log::warn!("could not write the RSS file {path}: {err}");
            }
            done(result, cx);
        });
    })
    .detach();
}

pub fn init(cx: &mut App) {
    if crate::demo::get(cx).is_some() {
        return;
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(45)).await;
        loop {
            cx.update(|cx| {
                for feed in custom_feeds::list(cx).iter().filter(|f| f.rss.is_some()).cloned().collect::<Vec<_>>() {
                    write(feed, cx, |_, _| {});
                }
            });
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use hn_api::StoryList;

    #[test]
    fn writes_an_rss_document() {
        let feed = Feed { id: "f".into(), name: "Rust & co".into(), base: StoryList::Top, words: vec!["rust".into()], min_points: 0, rss: None };
        let story = Item {
            id: 7,
            title: Some("Rust <3".into()),
            url: Some("https://a.dev/?x=1&y=2".into()),
            score: 120,
            descendants: 4,
            by: Some("ann".into()),
            time: 0,
            ..Item::default()
        };
        let ask = Item { id: 8, title: Some("Ask HN: rust?".into()), ..Item::default() };
        let xml = render(&feed, &[story, ask], 86_400);
        assert!(xml.contains("<title>Rust &amp; co</title>"));
        assert!(xml.contains("<lastBuildDate>Fri, 02 Jan 1970 00:00:00 +0000</lastBuildDate>"));
        assert!(xml.contains("<title>Rust &lt;3</title>\n    <link>https://a.dev/?x=1&amp;y=2</link>"));
        assert!(xml.contains("<comments>https://news.ycombinator.com/item?id=7</comments>"));
        assert!(xml.contains("<description>120 points · 4 comments · by ann</description>"));
        assert!(xml.contains("<link>https://news.ycombinator.com/item?id=8</link>"), "a post without a link points at its thread");
        assert_eq!(xml.matches("<item>").count(), 2);
    }
}
