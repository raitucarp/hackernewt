//! The tray menu's words, the same on every platform: what's unread in
//! Inbox, new from people you follow, and waiting in Read later, with
//! Next up: the unread story queued longest ago, opened straight away.

use std::sync::Mutex;

use gpui_kit::App;
use hn_api::ItemId;

use crate::state::{Route, read_later};

/// The story Next up opens, set on the app's side for the menu's.
static NEXT: Mutex<Option<(ItemId, String)>> = Mutex::new(None);

pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// "nothing new", or the unread replies and new posts.
pub fn summary(replies: usize, posts: usize) -> String {
    match (replies, posts) {
        (0, 0) => "nothing new".to_string(),
        (r, 0) => plural(r, "unread reply", "unread replies"),
        (0, f) => format!("{} from people you follow", plural(f, "new post", "new posts")),
        (r, f) => format!("{}, {} from people you follow", plural(r, "unread reply", "unread replies"), plural(f, "new post", "new posts")),
    }
}

pub fn inbox(replies: usize) -> String {
    match replies {
        0 => "Inbox: no unread replies".to_string(),
        n => format!("Inbox: {}", plural(n, "unread reply", "unread replies")),
    }
}

pub fn following(posts: usize) -> String {
    match posts {
        0 => "Following: nothing new".to_string(),
        n => format!("Following: {}", plural(n, "new post", "new posts")),
    }
}

/// The Read later entry: how many queued stories you haven't opened.
pub fn later(unread: usize) -> String {
    match unread {
        0 => "Read later: nothing unread".to_string(),
        n => format!("Read later: {n} unread"),
    }
}

/// Queued stories you haven't opened.
pub fn later_count(cx: &App) -> usize {
    read_later::counts(cx).0
}

/// Where the Read later entry goes.
pub fn later_route() -> Route {
    Route::Saved(Some(read_later::ID.into()))
}

/// Note the story Next up opens now.
pub fn refresh_next(cx: &App) {
    *NEXT.lock().unwrap_or_else(|e| e.into_inner()) = read_later::next_up(cx);
}

/// "Next up: <title>", cut to fit a menu, or that nothing is waiting.
pub fn next_label() -> String {
    match &*NEXT.lock().unwrap_or_else(|e| e.into_inner()) {
        Some((_, title)) => format!("Next up: {}", short(title, 40)),
        None => "Next up: nothing unread".to_string(),
    }
}

/// Whether Next up has a story to open.
pub fn has_next() -> bool {
    NEXT.lock().unwrap_or_else(|e| e.into_inner()).is_some()
}

/// What clicking Next up does: open its story, or just the window.
pub fn next_signal() -> super::Signal {
    match &*NEXT.lock().unwrap_or_else(|e| e.into_inner()) {
        Some((id, _)) => super::Signal::Go(Route::Item(*id)),
        None => super::Signal::Show,
    }
}

/// `text` cut to `most` characters, with an ellipsis when cut.
pub fn short(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        text.to_string()
    } else {
        format!("{}…", text.chars().take(most - 1).collect::<String>().trim_end())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn words_for_each_count() {
        assert_eq!(super::summary(0, 0), "nothing new");
        assert_eq!(super::summary(1, 2), "1 unread reply, 2 new posts from people you follow");
        assert_eq!((super::later(0).as_str(), super::later(3).as_str()), ("Read later: nothing unread", "Read later: 3 unread"));
        assert_eq!(super::short("Plain files outlive every app", 12), "Plain files…");
        assert_eq!(super::short("Short", 12), "Short");
    }
}
