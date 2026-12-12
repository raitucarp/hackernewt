//! "Export for Readwise…" on Highlights: every highlight as a spreadsheet
//! file in Readwise's import layout (Highlight, Title, Author, URL, Note,
//! Location, Date), so they can join the rest of your reading there. The
//! title is the story's, the author whoever wrote the passage, the URL its
//! Hacker News page; tags ride in the note as Readwise's ".tag" words.

use std::path::PathBuf;

use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Stateful, Window};
use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::state::highlights::{self, Highlight};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;
use crate::util::format::{csv_field as field, noun};

const HEAD: &str = "Highlight,Title,Author,URL,Note,Location,Date\r\n";

/// The note with each tag after it as ".tag", Readwise's way of tagging.
fn note(h: &Highlight) -> String {
    let tags = h.tags.iter().map(|t| format!(".{}", t.replace(' ', "-"))).collect::<Vec<_>>().join(" ");
    [h.note.trim(), &tags].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The file for `list`, times in `tz`.
pub fn csv(list: &[Highlight], tz: &TimeZone) -> String {
    let mut out = HEAD.to_string();
    for h in list {
        let date = Timestamp::from_second(h.added).map(|t| t.to_zoned_datetime(tz.clone()).strftime("%Y-%m-%d %H:%M:%S").to_string()).unwrap_or_default();
        let cells = [field(&h.quote), field(&h.title), field(&h.by), hn_api::endpoints::item_web(h.item), field(&note(h)), String::new(), date];
        out.push_str(&cells.join(","));
        out.push_str("\r\n");
    }
    out
}

/// The header's button.
pub(super) fn button(p: &Palette) -> Stateful<Div> {
    pill("highlights-readwise", "Export for Readwise…", AppIcon::Download, false, p).on_click(|_, window, cx| export(window, cx))
}

/// Ask where, then write every highlight there.
fn export(window: &mut Window, cx: &mut App) {
    let list = highlights::list(cx);
    let (body, count) = (csv(list, &TimeZone::system()), list.len());
    let home = std::env::home_dir().unwrap_or_default();
    let dir: PathBuf = Some(home.join("Documents")).filter(|d| d.is_dir()).unwrap_or(home);
    let day = crate::util::time::day(hn_cache::now());
    let picked = cx.prompt_for_new_path(&dir, Some(&format!("HackerNewt highlights for Readwise {day}.csv")));
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(path))) = picked.await else { return };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let said = match std::fs::write(&path, body) {
            Ok(()) => format!("Exported {count} {} to {name}: import it at readwise.io/import_bulk", noun(count, "highlight", "highlights")),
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
    fn lays_out_rows_the_way_readwise_reads_them() {
        let h = Highlight {
            item: 7,
            by: "ada".into(),
            title: "Plain files".into(),
            quote: "Files, \"forever\"".into(),
            note: "keep".into(),
            added: 1_796_904_000,
            tags: vec!["local first".into()],
            id: 1,
            article: false,
        };
        let line = format!("{HEAD}\"Files, \"\"forever\"\"\",Plain files,ada,https://news.ycombinator.com/item?id=7,keep .local-first,,2026-12-10 12:00:00\r\n");
        assert_eq!(csv(&[h], &TimeZone::UTC), line);
    }
}
