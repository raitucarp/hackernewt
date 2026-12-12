//! The palette's list for what was typed: pages, settings and actions,
//! plus collections, pinned threads, people you follow, unsent replies, your
//! tags (see `tags`) and stories already loaded, ranked
//! by how well they match. Some text is read as a target of its own: an
//! item number or Hacker News link, a site, or `@name`.

use gpui_kit::App;

use super::commands::{Command, Entry, Kind, fixed};
use super::matcher::{score, words};
use crate::state::{AppState, Route, collections, follows, pinned};
use crate::ui::icons::AppIcon;

/// Rows shown at most.
const LIMIT: usize = 40;
/// Loaded stories shown at most.
const STORIES: usize = 8;

/// Your pinned threads, newest pin first.
fn pins(cx: &App) -> Vec<Entry> {
    pinned::list(cx)
        .iter()
        .map(|p| Entry::new(p.title.clone(), "Pinned thread, at the top of the left panel", AppIcon::Pin, Kind::Pinned, Command::Go(Route::Item(p.id))))
        .collect()
}

/// Collections, pinned threads, the people you follow and your unsent replies.
fn yours(cx: &App) -> Vec<Entry> {
    let mut out: Vec<Entry> = collections::library(cx)
        .collections
        .iter()
        .map(|c| Entry::new(c.name.clone(), format!("Collection · {} saved", c.items.len()), AppIcon::Folder, Kind::Collection, Command::Go(Route::Saved(Some(c.id.clone())))))
        .collect();
    out.extend(pins(cx));
    out.extend(super::tags::entries(cx));
    out.extend(follows::list(cx).names().into_iter().map(|name| Entry::new(name.clone(), "Someone you follow", AppIcon::UserCheck, Kind::Person, Command::Go(Route::User(name)))));
    let switch = |name: String| Entry::new(format!("Switch to @{name}"), "Another account signed in here", AppIcon::Swap, Kind::Action, Command::Switch(name));
    out.extend(crate::state::account::accounts::others(cx).into_iter().map(switch));
    out.extend(crate::state::drafts::all(cx).into_iter().map(|(parent, draft)| {
        let start: String = draft.text.split_whitespace().take(8).collect::<Vec<_>>().join(" ");
        let hint = format!("Unsent reply draft, typed {}", crate::util::time::ago_phrase(draft.at));
        Entry::new(format!("Reply: {start}"), hint, AppIcon::Quill, Kind::Draft, Command::Go(Route::Item(parent)))
    }));
    out
}

/// Loaded stories whose title matches, best first.
fn stories(query: &str, cx: &App) -> Vec<(i32, Entry)> {
    let store = AppState::items(cx).read(cx);
    let mut hits: Vec<(i32, Entry)> = store
        .stories()
        .filter_map(|item| {
            let s = words(query, item.title())?;
            let hint = format!("{} points · {} comments · {}", item.score, item.descendants, item.author());
            Some((s, Entry::new(item.title(), hint, AppIcon::NavTop, Kind::Story, Command::Go(Route::Item(item.id)))))
        })
        .collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.title.cmp(&b.1.title)));
    hits.truncate(STORIES);
    hits
}

/// Targets read straight from the text: `#123`, an HN link, `@name`, a site.
pub fn direct(query: &str) -> Vec<Entry> {
    let q = query.trim();
    let mut out = Vec::new();
    let digits = q.trim_start_matches('#');
    if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
        if let Ok(id) = digits.parse() {
            out.push(Entry::new(format!("Open item #{id}"), "A story or comment by its number", AppIcon::Thread, Kind::Action, Command::Go(Route::Item(id))));
        }
    } else if let Some(route) = crate::util::links::hn_route(q) {
        out.push(Entry::new("Open this Hacker News link", q, AppIcon::Link, Kind::Action, Command::Go(route)));
    } else if let Some(name) = crate::util::links::handle(q) {
        out.push(Entry::new(format!("Open {name}'s profile"), "Their posts, karma and about text", AppIcon::User, Kind::Person, Command::Go(Route::User(name.to_string()))));
    } else if !q.contains(' ') && q.contains('.') && !q.starts_with('.') && !q.ends_with('.') && !q.contains('/') {
        let host = q.trim_start_matches("www.").to_lowercase();
        out.push(Entry::new(format!("Stories from {host}"), "Everything posted from this site", AppIcon::Globe, Kind::Page, Command::Go(Route::Domain(host))));
    }
    out
}

/// The rows for `query`. Empty text lists what you ran lately, your pinned
/// threads, then everything fixed.
pub fn results(query: &str, recent: &[Entry], cx: &App) -> Vec<Entry> {
    let query = query.trim();
    let fixed = fixed(cx);
    if query.is_empty() {
        let mut out: Vec<Entry> = super::tags::recent(cx);
        out.extend(recent.iter().filter(|r| !out.iter().any(|t| t.command == r.command)).cloned().collect::<Vec<_>>());
        out.extend(pins(cx).into_iter().filter(|e| !recent.iter().any(|r| r.command == e.command)));
        out.extend(fixed.into_iter().filter(|e| !recent.iter().any(|r| r.command == e.command)));
        out.truncate(LIMIT);
        return out;
    }
    let mut ranked: Vec<(i32, Entry)> = fixed
        .into_iter()
        .chain(yours(cx))
        .filter_map(|e| {
            let best = score(query, &e.title).map(|s| s + 20).max(words(query, &e.hint))?;
            // What you ran lately floats up a little.
            let used = if recent.iter().any(|r| r.command == e.command) { 15 } else { 0 };
            Some((best + used, e))
        })
        .collect();
    ranked.extend(stories(query, cx));
    ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
    let mut out = direct(query);
    out.extend(ranked.into_iter().map(|(_, e)| e).take(LIMIT));
    out.push(Entry::new(format!("Search Hacker News for “{query}”"), "Stories and comments, through Algolia", AppIcon::Search, Kind::Action, Command::Search(query.to_string())));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_targets_from_the_text() {
        assert_eq!(direct("#42")[0].command, Command::Go(Route::Item(42)));
        assert_eq!(direct("42")[0].command, Command::Go(Route::Item(42)));
        assert_eq!(direct("@pg")[0].command, Command::Go(Route::User("pg".into())));
        assert_eq!(direct("www.GitHub.com")[0].command, Command::Go(Route::Domain("github.com".into())));
        assert_eq!(direct("https://news.ycombinator.com/item?id=7")[0].command, Command::Go(Route::Item(7)));
        assert!(direct("dark theme").is_empty());
        assert!(direct("@").is_empty());
    }
}
