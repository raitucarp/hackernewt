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
}
