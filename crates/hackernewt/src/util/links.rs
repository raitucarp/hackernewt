//! Where a link in a post goes: Hacker News items and profiles open inside
//! the app, everything else in the browser.

use gpui_kit::App;
use url::Url;

use crate::state::{AppState, Route};

/// The in-app route for a news.ycombinator.com item or user link.
pub fn hn_route(link: &str) -> Option<Route> {
    let url = Url::parse(link).ok()?;
    if url.host_str()?.trim_start_matches("www.") != "news.ycombinator.com" {
        return None;
    }
    let id = url.query_pairs().find(|(k, _)| k == "id").map(|(_, v)| v.into_owned())?;
    match url.path() {
        "/item" => id.parse().ok().map(Route::Item),
        "/user" => Some(Route::User(id)),
        _ => None,
    }
}

/// The name in `@name`, if `text` is one.
pub fn handle(text: &str) -> Option<&str> {
    text.strip_prefix('@').filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'))
}

/// A page `text` names outright: `#123`, `@name` or a Hacker News link.
pub fn jump(text: &str) -> Option<Route> {
    let text = text.trim();
    if let Some(digits) = text.strip_prefix('#').filter(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())) {
        return digits.parse().ok().map(Route::Item);
    }
    handle(text).map(|name| Route::User(name.to_string())).or_else(|| hn_route(text))
}

/// Follow a link clicked in a post body.
pub fn follow(link: &str, cx: &mut App) {
    match hn_route(link) {
        Some(route) => AppState::go(route, cx),
        None => super::browser::open(link, cx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hn_links_stay_in_the_app() {
        assert_eq!(hn_route("https://news.ycombinator.com/item?id=42"), Some(Route::Item(42)));
        assert_eq!(hn_route("https://news.ycombinator.com/user?id=pg"), Some(Route::User("pg".into())));
        assert_eq!(hn_route("https://example.com/item?id=42"), None);
        assert_eq!(hn_route("https://news.ycombinator.com/news"), None);
    }

    #[test]
    fn jumps_are_numbers_names_and_links() {
        assert_eq!(jump(" #8863 "), Some(Route::Item(8863)));
        assert_eq!(jump("@pg"), Some(Route::User("pg".into())));
        assert_eq!(jump("https://news.ycombinator.com/item?id=7"), Some(Route::Item(7)));
        assert_eq!(jump("1984"), None, "a bare number is a search");
        assert_eq!(jump("#"), None);
        assert_eq!(jump("@"), None);
        assert_eq!(jump("@two words"), None);
        assert_eq!(jump("rust async"), None);
    }
}
