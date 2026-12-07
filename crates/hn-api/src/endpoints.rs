//! URL builders for every remote endpoint the app talks to.

use crate::model::{ItemId, StoryList};

pub const FIREBASE_BASE: &str = "https://hacker-news.firebaseio.com/v0";
pub const ALGOLIA_BASE: &str = "https://hn.algolia.com/api/v1";
pub const HN_WEB: &str = "https://news.ycombinator.com";

pub fn item(id: ItemId) -> String {
    format!("{FIREBASE_BASE}/item/{id}.json")
}

pub fn user(name: &str) -> String {
    format!("{FIREBASE_BASE}/user/{name}.json")
}

pub fn list(list: StoryList) -> String {
    format!("{FIREBASE_BASE}/{}.json", list.endpoint())
}

pub fn max_item() -> String {
    format!("{FIREBASE_BASE}/maxitem.json")
}

pub fn updates() -> String {
    format!("{FIREBASE_BASE}/updates.json")
}

pub fn updated_items() -> String {
    format!("{FIREBASE_BASE}/updates/items.json")
}

pub fn updated_profiles() -> String {
    format!("{FIREBASE_BASE}/updates/profiles.json")
}

/// Link to the item on the Hacker News website.
pub fn item_web(id: ItemId) -> String {
    format!("{HN_WEB}/item?id={id}")
}

/// Link to the user profile on the Hacker News website.
/// Every submission from a site, on news.ycombinator.com.
pub fn site_web(domain: &str) -> String {
    format!("{HN_WEB}/from?site={domain}")
}

pub fn user_web(name: &str) -> String {
    format!("{HN_WEB}/user?id={name}")
}
