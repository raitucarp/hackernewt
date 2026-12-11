//! "Save as Markdown" on the Your week card: the week's numbers, then the
//! stories you read and the posts you saved in the last seven days, each
//! linked, as a Markdown file you choose where to keep, after a preview
//! (see `week_preview`).

use std::path::PathBuf;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Window};
use hn_api::endpoints;

use crate::state::weekly::Week;
use crate::state::{AppState, collections, reading};
use crate::util::format::noun;

const WEEK: i64 = 7 * 86_400;

/// A story: its title and the page it links to (the thread for Ask HN).
pub struct Line {
    pub title: String,
    pub url: String,
}

/// The file, for `week`, the stories `read` and the posts `saved`, on `day`.
pub fn markdown(week: &Week, read: &[Line], saved: &[Line], day: &str) -> String {
    let mut out = format!("# My week on Hacker News\n\nThe seven days to {day}.\n\n");
    out.push_str(&format!("- **{}** {} read", week.stories, noun(week.stories, "story", "stories")));
    out.push_str(&week.trend().map(|t| format!(", {t}\n")).unwrap_or_else(|| "\n".into()));
    if let Some((day, n)) = &week.busiest {
        out.push_str(&format!("- Busiest day: **{day}**, {n} {}\n", noun(*n, "story", "stories")));
    }
    if week.minutes > 0 {
        out.push_str(&format!("- About **{} min** of articles\n", week.minutes));
    }
    out.push_str(&format!("- {} {} kept, {} {} saved\n", week.highlights, noun(week.highlights, "highlight", "highlights"), week.saved, noun(week.saved, "post", "posts")));
    if !week.sites.is_empty() {
        let sites: Vec<String> = week.sites.iter().map(|(site, n)| format!("{site} ({n})")).collect();
        out.push_str(&format!("- Most read: {}\n", sites.join(", ")));
    }
    for (heading, lines) in [("Read", read), ("Saved", saved)] {
        if lines.is_empty() {
            continue;
        }
        out.push_str(&format!("\n## {heading}\n\n"));
        for line in lines {
            out.push_str(&format!("- [{}]({})\n", line.title.replace(['[', ']'], ""), line.url));
        }
    }
    out
}

/// The week's stories read and posts saved, newest first.
pub(super) fn lines(cx: &App) -> (Vec<Line>, Vec<Line>) {
    let since = hn_cache::now() - WEEK;
    let store = AppState::items(cx).read(cx);
    let line = |id, title: Option<String>| {
        let item = store.get(id);
        let url = item.and_then(|i| i.url.clone()).unwrap_or_else(|| endpoints::item_web(id));
        Line { title: title.or_else(|| item.map(|i| i.title().to_string())).unwrap_or_else(|| format!("Story {id}")), url }
    };
    let read = reading::history(cx).into_iter().filter(|(_, m)| m.at >= since).map(|(id, _)| line(id, None)).collect();
    let lib = collections::library(cx);
    let mut marks: Vec<_> = lib.collections.iter().flat_map(|c| c.items.iter()).filter(|b| b.added >= since).collect();
    marks.sort_by_key(|b| std::cmp::Reverse(b.added));
    marks.dedup_by_key(|b| b.id);
    let saved = marks.into_iter().map(|b| line(b.id, Some(b.title.clone()).filter(|t| !t.is_empty()))).collect();
    (read, saved)
}

/// Ask where, then write `body` (the week, as the preview has it) there.
pub(super) fn write(body: String, window: &mut Window, cx: &mut App) {
    let day = crate::util::time::day(hn_cache::now());
    let home = std::env::home_dir().unwrap_or_default();
    let dir: PathBuf = Some(home.join("Documents")).filter(|d| d.is_dir()).unwrap_or(home);
    let picked = cx.prompt_for_new_path(&dir, Some(&format!("My week to {}.md", day.replace([',', '/'], ""))));
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(path))) = picked.await else { return };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let said = match std::fs::write(&path, body) {
            Ok(()) => format!("Saved your week to {name}"),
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
    fn sums_up_then_lists() {
        let week = Week { stories: 6, before: 5, busiest: Some(("Tuesday".into(), 3)), sites: vec![("inkwell.press".into(), 2)], ..Week::default() };
        let read = [Line { title: "A [great] post".into(), url: "https://a.example/".into() }];
        let text = markdown(&week, &read, &[], "Dec 11");
        assert!(text.starts_with("# My week on Hacker News\n\nThe seven days to Dec 11."));
        assert!(text.contains("- **6** stories read, up 20% on the week before\n"));
        assert!(text.contains("- Most read: inkwell.press (2)\n"));
        assert!(text.contains("## Read\n\n- [A great post](https://a.example/)\n") && !text.contains("## Saved"));
    }
}
