//! The tray menu's words, the same on every platform: what's unread in
//! Inbox, new from people you follow, and waiting in Read later.

use gpui_kit::App;

use crate::state::{Route, read_later};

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

#[cfg(test)]
mod tests {
    #[test]
    fn words_for_each_count() {
        assert_eq!(super::summary(0, 0), "nothing new");
        assert_eq!(super::summary(1, 2), "1 unread reply, 2 new posts from people you follow");
        assert_eq!((super::later(0).as_str(), super::later(3).as_str()), ("Read later: nothing unread", "Read later: 3 unread"));
    }
}
