//! The page rows under the feeds: Rising, Saved, Watching, Following and
//! Inbox, each with its hint and, where there is news, a count.

use super::nav::Page;
use crate::state::Route;
use crate::ui::icons::AppIcon;

/// The Saved row: every bookmark and collection.
pub fn saved(count: usize) -> Page {
    let hint = match count {
        0 => "Bookmarks and collections".to_string(),
        1 => "1 bookmark".to_string(),
        n => format!("{n} bookmarks"),
    };
    Page { id: "nav-saved", label: "Saved", hint, icon: AppIcon::Bookmark, active_icon: AppIcon::BookmarkFilled, route: Route::Saved(None), badge: 0 }
}

/// The Read later row: how many queued stories you haven't opened.
pub fn later(unread: usize, total: usize) -> Page {
    let hint = match (unread, total) {
        (_, 0) => "Stories to come back to".to_string(),
        (0, _) => "All read".to_string(),
        (n, _) => format!("{n} to read"),
    };
    let route = Route::Saved(Some(crate::state::read_later::ID.to_string()));
    Page { id: "nav-later", label: "Read later", hint, icon: AppIcon::Later, active_icon: AppIcon::Later, route, badge: 0 }
}

/// The Daily digest row: the day's top stories you haven't opened.
pub fn digest() -> Page {
    Page { id: "nav-digest", label: "Daily digest", hint: "Top stories you missed".into(), icon: AppIcon::News, active_icon: AppIcon::News, route: Route::Digest, badge: 0 }
}

/// The Rising row, under the feeds: how many stories are climbing fast.
pub fn rising(climbing: usize) -> Page {
    let hint = match climbing {
        0 => "Climbing fastest right now".to_string(),
        n => format!("{n} climbing fast"),
    };
    Page { id: "nav-rising", label: "Rising", hint, icon: AppIcon::Trend, active_icon: AppIcon::Trend, route: Route::Rising, badge: 0 }
}

/// The Past row: any day's front page, yesterday's first.
pub fn past() -> Page {
    let yesterday = crate::panels::center::past::yesterday();
    let hint = "Front pages of days gone by".to_string();
    Page { id: "nav-past", label: "Past", hint, icon: AppIcon::Calendar, active_icon: AppIcon::Calendar, route: Route::Past(yesterday), badge: 0 }
}

/// The Who is hiring row: this month's job postings.
pub fn hiring() -> Page {
    let hint = "This month's job postings".to_string();
    Page { id: "nav-hiring", label: "Who is hiring", hint, icon: AppIcon::Briefcase, active_icon: AppIcon::Briefcase, route: Route::Hiring, badge: 0 }
}

/// The Watching row: stories you watch, with how many have new comments,
/// and the comments since the last Catch up.
pub fn watching(count: usize, fresh: usize, since: i64) -> Page {
    let hint = match (count, fresh) {
        (_, 1) => "1 story with new comments".to_string(),
        (_, n) if n > 1 => format!("{n} stories with new comments"),
        (0, _) => "Stories you watch".to_string(),
        (1, _) => "1 story".to_string(),
        (n, _) => format!("{n} stories"),
    };
    let hint = match since {
        0 => hint,
        n => format!("{hint} · {n} since Catch up"),
    };
    Page { id: "nav-watching", label: "Watching", hint, icon: AppIcon::Eye, active_icon: AppIcon::EyeOn, route: Route::Watching, badge: fresh }
}

/// The History row: the stories you've read.
pub fn history(count: usize) -> Page {
    let hint = match count {
        0 => "Stories you've read".to_string(),
        1 => "1 story read".to_string(),
        n => format!("{n} stories read"),
    };
    Page { id: "nav-history", label: "History", hint, icon: AppIcon::Clock, active_icon: AppIcon::Clock, route: Route::History, badge: 0 }
}

/// The Highlights row: passages you kept.
pub fn highlights(count: usize) -> Page {
    let hint = match count {
        0 => "Passages you keep".to_string(),
        1 => "1 passage".to_string(),
        n => format!("{n} passages"),
    };
    Page { id: "nav-highlights", label: "Highlights", hint, icon: AppIcon::Highlight, active_icon: AppIcon::Highlight, route: Route::Highlights, badge: 0 }
}

/// The Following row: recent posts by the people you follow.
pub fn following(count: usize, unseen: usize) -> Page {
    let hint = match (count, unseen) {
        (_, 1) => "1 new post".to_string(),
        (_, n) if n > 1 => format!("{n} new posts"),
        (0, _) => "People you follow".to_string(),
        (1, _) => "1 person".to_string(),
        (n, _) => format!("{n} people"),
    };
    Page { id: "nav-following", label: "Following", hint, icon: AppIcon::Users, active_icon: AppIcon::UserCheck, route: Route::Following, badge: unseen }
}

/// The Inbox row: replies to the watched user, with the unread count.
pub fn inbox(name: Option<&str>, unread: usize) -> Page {
    let hint = match (name, unread) {
        (None, _) => "Replies to you".to_string(),
        (Some(_), 1) => "1 new reply".to_string(),
        (Some(_), n) if n > 1 => format!("{n} new replies"),
        (Some(name), _) => format!("Replies to @{name}"),
    };
    Page { id: "nav-inbox", label: "Inbox", hint, icon: AppIcon::Inbox, active_icon: AppIcon::Inbox, route: Route::Inbox, badge: unread }
}
