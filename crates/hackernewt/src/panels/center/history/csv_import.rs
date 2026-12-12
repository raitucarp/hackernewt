//! "Import CSV…" in History's header: read a file "Export CSV…" wrote
//! (from this computer or another) and add its visits to History. A story
//! already there keeps whichever visit is later, so importing the same
//! file twice changes nothing. Any CSV with `opened` and `thread` columns
//! will do; `comments_seen` is used when present.

use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, PathPromptOptions, Window};
use hn_api::ItemId;
use hn_cache::ReadMark;
use jiff::tz::TimeZone;

use crate::state::reading;
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::util::format::noun;

pub(super) fn button(p: &Palette) -> AnyElement {
    crate::ui::pill::pill("history-import", "Import CSV…", AppIcon::Upload, false, p).on_click(|_, window, cx| import(window, cx)).into_any_element()
}

/// The rows of a CSV file, quoted fields and all.
pub fn rows(text: &str) -> Vec<Vec<String>> {
    let (mut rows, mut row, mut cell, mut quoted) = (Vec::new(), Vec::new(), String::new(), false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, quoted) {
            ('"', true) if chars.peek() == Some(&'"') => cell.push(chars.next().unwrap_or('"')),
            ('"', _) => quoted = !quoted,
            (',', false) => row.push(std::mem::take(&mut cell)),
            ('\n', false) => {
                row.push(std::mem::take(&mut cell).trim_end_matches('\r').to_string());
                rows.push(std::mem::take(&mut row));
            }
            _ => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

/// The visits in `text`: the story from the thread link, when it was
/// opened (`2026-12-10 14:05`, on `tz`'s clock) and the comments seen.
pub fn visits(text: &str, tz: &TimeZone) -> Vec<(ItemId, ReadMark)> {
    let rows = rows(text.trim_start_matches('\u{feff}'));
    let Some((head, body)) = rows.split_first() else { return Vec::new() };
    let col = |name: &str| head.iter().position(|h| h.trim().eq_ignore_ascii_case(name));
    let (Some(opened), Some(thread)) = (col("opened"), col("thread")) else { return Vec::new() };
    let seen = col("comments_seen");
    body.iter()
        .filter_map(|row| {
            let id = row.get(thread)?.split("id=").nth(1)?.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?;
            let at = jiff::civil::DateTime::strptime("%Y-%m-%d %H:%M", row.get(opened)?.trim()).ok()?.to_zoned_datetime(tz.clone()).ok()?.timestamp().as_second();
            let seen = seen.and_then(|s| row.get(s)?.trim().parse().ok()).unwrap_or(0);
            Some((id, ReadMark { at, seen }))
        })
        .collect()
}

/// Ask for a file, then add its visits and say how many.
pub(super) fn import(window: &mut Window, cx: &mut App) {
    let picked = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: Some("Import".into()) });
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(paths))) = picked.await else { return };
        let Some(path) = paths.into_iter().next() else { return };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let said = match std::fs::read_to_string(&path) {
            Ok(text) => {
                let found = visits(&text, &TimeZone::system());
                let listed = found.len();
                match (listed, cx.update(|cx| reading::merge(found, cx))) {
                    (0, _) => format!("No stories found in {name}: it needs opened and thread columns, as Export CSV writes"),
                    (_, 0) => format!("Everything in {name} is already in History"),
                    (_, n) => format!("Added {n} {} to History from {name}", noun(n, "visit", "visits")),
                }
            }
            Err(err) => format!("Could not read {name}: {err}"),
        };
        let _ = handle.update(cx, |_, window, cx| window.push_notification(said, cx));
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_export_writes() {
        let row = super::super::csv::Row { opened: 1_796_904_000, title: "Hello, \"world\"".into(), thread: hn_api::endpoints::item_web(42), seen: 4, ..Default::default() };
        let text = super::super::csv::csv(&[row], &TimeZone::UTC);
        assert_eq!(visits(&text, &TimeZone::UTC), [(42, ReadMark { at: 1_796_904_000, seen: 4 })]);
        assert_eq!(rows("a,\"b,\"\"c\"\"\"\r\nd,e"), [vec!["a".to_string(), "b,\"c\"".into()], vec!["d".into(), "e".into()]]);
        assert!(visits("title,url\r\nx,y\r\n", &TimeZone::UTC).is_empty());
    }
}
