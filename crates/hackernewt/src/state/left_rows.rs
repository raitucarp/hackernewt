//! The left panel's rows in your order, some perhaps hidden. Two groups
//! keep their place: the feeds (with Rising, Past and Who is hiring) and
//! your pages (Saved to Inbox); rows move within their group. Saved in
//! preferences as row keys, so new rows simply join at their group's end.

use gpui_kit::App;
use hn_api::StoryList;

use super::prefs;

/// The feed group, in its first order.
pub fn feeds() -> Vec<&'static str> {
    StoryList::ALL.iter().map(|l| l.key()).chain(["rising", "digest", "past", "hiring"]).collect()
}

/// The pages group, in its first order.
pub const PAGES: [&str; 7] = ["saved", "later", "watching", "history", "highlights", "following", "inbox"];

/// What a row is called, for menus and Settings.
pub fn label(key: &str) -> &'static str {
    match key {
        "rising" => "Rising",
        "digest" => "Daily digest",
        "past" => "Past",
        "hiring" => "Who is hiring",
        "saved" => "Saved",
        "later" => "Read later",
        "watching" => "Watching",
        "history" => "History",
        "highlights" => "Highlights",
        "following" => "Following",
        "inbox" => "Inbox",
        key => StoryList::ALL.iter().find(|l| l.key() == key).map_or("", |l| l.label()),
    }
}

fn group(key: &str) -> Vec<&'static str> {
    if PAGES.contains(&key) { PAGES.to_vec() } else { feeds() }
}

/// `group` in your order, hidden rows included.
fn arranged(group: &[&'static str], cx: &App) -> Vec<&'static str> {
    let order = &prefs::get(cx).left_order;
    let mut keys: Vec<&'static str> = order.iter().filter_map(|k| group.iter().find(|g| **g == k.as_str()).copied()).collect();
    keys.extend(group.iter().filter(|g| !keys.contains(g)).copied().collect::<Vec<_>>());
    keys
}

/// The rows of `group` to show, in order.
pub fn shown(group: &[&'static str], cx: &App) -> Vec<&'static str> {
    let hidden = &prefs::get(cx).left_hidden;
    arranged(group, cx).into_iter().filter(|k| !hidden.iter().any(|h| h == k)).collect()
}

pub fn hidden(cx: &App) -> Vec<&'static str> {
    let hidden = &prefs::get(cx).left_hidden;
    feeds().into_iter().chain(PAGES).filter(|k| hidden.iter().any(|h| h == k)).collect()
}

/// Save the order with `group` arranged as `keys`.
fn store(keys: Vec<&'static str>, cx: &mut App) {
    let other: Vec<&'static str> = if PAGES.contains(&keys[0]) { arranged(&feeds(), cx) } else { arranged(&PAGES, cx) };
    let (feeds, pages) = if PAGES.contains(&keys[0]) { (other, keys) } else { (keys, other) };
    prefs::update(cx, |p| p.left_order = feeds.into_iter().chain(pages).map(String::from).collect());
}

/// Put `key` just before `target` (dragging onto a row); other groups are left alone.
pub fn move_before(key: &str, target: &str, cx: &mut App) {
    let group = group(key);
    if key == target || !group.contains(&target) {
        return;
    }
    let mut keys = arranged(&group, cx);
    let Some(from) = keys.iter().position(|k| *k == key) else { return };
    let moving = keys.remove(from);
    let to = keys.iter().position(|k| *k == target).unwrap_or(keys.len());
    keys.insert(to, moving);
    store(keys, cx);
}

/// Move `key` one shown row up (`by` -1) or down (1).
pub fn step(key: &str, by: isize, cx: &mut App) {
    let group = group(key);
    let shown = shown(&group, cx);
    let Some(at) = shown.iter().position(|k| *k == key) else { return };
    let Some(&next) = shown.get(at.wrapping_add_signed(by)) else { return };
    let mut keys = arranged(&group, cx);
    let (a, b) = (keys.iter().position(|k| *k == key), keys.iter().position(|k| *k == next));
    if let (Some(a), Some(b)) = (a, b) {
        keys.swap(a, b);
        store(keys, cx);
    }
}

pub fn hide(key: &str, cx: &mut App) {
    let key = key.to_string();
    prefs::update(cx, |p| {
        if !p.left_hidden.contains(&key) {
            p.left_hidden.push(key);
        }
    });
}

pub fn show(key: &str, cx: &mut App) {
    prefs::update(cx, |p| p.left_hidden.retain(|h| h != key));
}

/// Every row back, in the first order.
pub fn reset(cx: &mut App) {
    prefs::update(cx, |p| {
        p.left_order.clear();
        p.left_hidden.clear();
    });
}
