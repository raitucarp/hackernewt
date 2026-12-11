//! "Export CSV…" in History's header: every story you've opened, latest
//! first, as a spreadsheet file you choose where to keep, with when you
//! last opened it, its title, site and links, the comments then and now,
//! and its article's minutes where known.

use std::path::PathBuf;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Window};
use hn_api::endpoints;
use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::state::{AppState, reading, reading_time};

/// One visit.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Row {
    pub opened: i64,
    pub title: String,
    pub site: String,
    pub url: String,
    pub thread: String,
    pub seen: u32,
    pub comments: Option<u32>,
    pub minutes: Option<usize>,
}

const HEAD: &str = "opened,title,site,url,thread,comments_seen,comments_now,article_minutes\r\n";

/// A field, quoted when it holds a comma, quote or line break.
fn field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

/// The file for `rows`, times in `tz`.
pub fn csv(rows: &[Row], tz: &TimeZone) -> String {
    let mut out = HEAD.to_string();
    for row in rows {
        let opened = Timestamp::from_second(row.opened).map(|t| t.to_zoned_datetime(tz.clone()).strftime("%Y-%m-%d %H:%M").to_string()).unwrap_or_default();
        let n = |v: Option<String>| v.unwrap_or_default();
        let cells = [
            opened,
            field(&row.title),
            field(&row.site),
            field(&row.url),
            field(&row.thread),
            row.seen.to_string(),
            n(row.comments.map(|c| c.to_string())),
            n(row.minutes.map(|m| m.to_string())),
        ];
        out.push_str(&cells.join(","));
        out.push_str("\r\n");
    }
    out
}

/// Every visit in History, latest first.
fn rows(cx: &App) -> Vec<Row> {
    let store = AppState::items(cx).read(cx);
    reading::history(cx)
        .into_iter()
        .map(|(id, mark)| {
            let item = store.get(id);
            Row {
                opened: mark.at,
                title: item.map(|i| i.title().to_string()).unwrap_or_else(|| format!("Story {id}")),
                site: item.and_then(|i| i.domain()).unwrap_or_default(),
                url: item.and_then(|i| i.url.clone()).unwrap_or_default(),
                thread: endpoints::item_web(id),
                seen: mark.seen,
                comments: item.and_then(|i| u32::try_from(i.descendants).ok()),
                minutes: item.and_then(|i| reading_time::article(i, cx)),
            }
        })
        .collect()
}

/// Ask where, then write the whole history there.
pub(super) fn export(window: &mut Window, cx: &mut App) {
    let body = csv(&rows(cx), &TimeZone::system());
    let count = reading::count(cx);
    let day = crate::util::time::day(hn_cache::now());
    let home = std::env::home_dir().unwrap_or_default();
    let dir: PathBuf = Some(home.join("Documents")).filter(|d| d.is_dir()).unwrap_or(home);
    let picked = cx.prompt_for_new_path(&dir, Some(&format!("HackerNewt history {day}.csv")));
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(path))) = picked.await else { return };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let said = match std::fs::write(&path, body) {
            Ok(()) => format!("Exported {count} {} to {name}", crate::util::format::noun(count, "story", "stories")),
            Err(err) => format!("Could not write {name}: {err}"),
        };
        let _ = handle.update(cx, |_, window, cx| window.push_notification(said, cx));
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_what_needs_it() {
        let row = Row { opened: 1_796_904_000, title: "Hello, \"world\"".into(), site: "a.com".into(), seen: 4, comments: Some(9), ..Row::default() };
        let text = csv(&[row], &TimeZone::UTC);
        assert_eq!(text, format!("{HEAD}2026-12-10 12:00,\"Hello, \"\"world\"\"\",a.com,,,4,9,\r\n"));
    }
}
