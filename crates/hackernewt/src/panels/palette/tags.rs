//! Tags in the palette: each tag on your saved posts and on your
//! highlights is a row of its own, "#rust · 3 saved posts". Running one
//! opens Saved or Highlights showing only what carries it; the page takes
//! the tag the next time it draws (see `take`). With nothing typed, the
//! tags you used last (see `state::recent_tags`) come first.

use gpui_kit::{App, Global};

use super::commands::{Command, Entry, Kind};
use crate::state::recent_tags::{self, On};
use crate::state::{AppState, Route, collections, highlights};
use crate::ui::icons::AppIcon;
use crate::util::format::noun;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Saved,
    Highlights,
}

/// The tag asked for, and the page it's for, until that page takes it.
struct Asked(Option<(Page, String)>);

impl Global for Asked {}

/// A row for every tag in use: saved posts' first, then highlights'.
pub fn entries(cx: &App) -> Vec<Entry> {
    let saved = collections::library(cx).all_tags().into_iter().map(|(tag, n)| {
        let hint = format!("Tag · {n} saved {}", noun(n, "post", "posts"));
        Entry::new(format!("#{tag}"), hint, AppIcon::Tag, Kind::Tag, Command::Tag(Page::Saved, tag))
    });
    let kept = highlights::tag_counts(highlights::list(cx)).into_iter().map(|(tag, n)| {
        let hint = format!("Highlight tag · {n} {}", noun(n, "passage", "passages"));
        Entry::new(format!("#{tag}"), hint, AppIcon::Highlight, Kind::Tag, Command::Tag(Page::Highlights, tag))
    });
    saved.chain(kept).collect()
}

/// The tags you used last that are still in use, latest first.
pub fn recent(cx: &App) -> Vec<Entry> {
    let (saved, kept) = (collections::library(cx).all_tags(), highlights::tag_counts(highlights::list(cx)));
    recent_tags::list(cx)
        .into_iter()
        .filter_map(|(on, tag)| {
            let (page, counts, what, icon) = match on {
                On::Saved => (Page::Saved, &saved, ("saved post", "saved posts"), AppIcon::Tag),
                On::Highlights => (Page::Highlights, &kept, ("passage", "passages"), AppIcon::Highlight),
            };
            let n = counts.iter().find(|(t, _)| *t == tag)?.1;
            let hint = format!("Recent tag · {n} {}", noun(n, what.0, what.1));
            Some(Entry::new(format!("#{tag}"), hint, icon, Kind::Tag, Command::Tag(page, tag)))
        })
        .collect()
}

/// Go to `page`, showing only `tag`.
pub fn open(page: Page, tag: &str, cx: &mut App) {
    recent_tags::note(if page == Page::Saved { On::Saved } else { On::Highlights }, tag, cx);
    cx.set_global(Asked(Some((page, tag.to_string()))));
    AppState::go(if page == Page::Saved { Route::Saved(None) } else { Route::Highlights }, cx);
    cx.refresh_windows();
}

/// The tag asked for on `page`, if any; asked once, taken once.
pub fn take(page: Page, cx: &mut App) -> Option<String> {
    let asked = cx.try_global::<Asked>()?.0.as_ref().filter(|(p, _)| *p == page)?.1.clone();
    cx.set_global(Asked(None));
    Some(asked)
}
