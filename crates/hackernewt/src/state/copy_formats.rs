//! Your own Copy formats: a name and a line with placeholders, offered in
//! a story's Copy ▸ menu as "Copy as <name>". Kept as the `copy_formats`
//! setting, in the order you added them.

use gpui_kit::{App, Global};
use hn_api::{Item, endpoints};
use serde::{Deserialize, Serialize};

use super::AppState;

const KEY: &str = "copy_formats";

/// The placeholders a format can use, and what each becomes.
pub const PLACEHOLDERS: [(&str, &str); 8] = [
    ("{title}", "the title"),
    ("{url}", "the article link (or the thread's, for Ask HN)"),
    ("{hn}", "the Hacker News link"),
    ("{site}", "the article's site"),
    ("{author}", "who posted it"),
    ("{points}", "its points"),
    ("{comments}", "how many comments"),
    ("{id}", "its ID"),
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Format {
    pub name: String,
    pub line: String,
}

#[derive(Default)]
struct Formats(Vec<Format>);

impl Global for Formats {}

pub fn init(cx: &mut App) {
    let saved: Vec<Format> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Formats(saved));
}

pub fn all(cx: &App) -> Vec<Format> {
    cx.try_global::<Formats>().map(|f| f.0.clone()).unwrap_or_default()
}

fn save(list: Vec<Format>, cx: &mut App) {
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &list)
    {
        log::warn!("could not save the copy formats: {err}");
    }
    cx.set_global(Formats(list));
    cx.refresh_windows();
}

/// Add a format, or replace the one with that name; what to say, or why not.
pub fn add(name: &str, line: &str, cx: &mut App) -> Result<String, &'static str> {
    let (name, line) = (name.trim(), line.trim());
    if name.is_empty() || line.is_empty() {
        return Err("Give the format a name and a line");
    }
    if !PLACEHOLDERS.iter().any(|(p, _)| line.contains(p)) {
        return Err("Use at least one placeholder, such as {title} or {url}");
    }
    let mut list = all(cx);
    let format = Format { name: name.to_string(), line: line.to_string() };
    match list.iter_mut().find(|f| f.name == name) {
        Some(old) => *old = format,
        None => list.push(format),
    }
    save(list, cx);
    Ok(format!("Copy ▸ now offers \u{201c}Copy as {name}\u{201d}"))
}

pub fn remove(name: &str, cx: &mut App) {
    save(all(cx).into_iter().filter(|f| f.name != name).collect(), cx);
}

/// Demo mode: `"copy_formats": [{name, line}]`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    if let Some(list) = app.get("copy_formats").and_then(|v| serde_json::from_value::<Vec<Format>>(v.clone()).ok()) {
        cx.set_global(Formats(list));
    }
}

/// `line` with `item`'s details in place of the placeholders.
pub fn fill(line: &str, item: &Item) -> String {
    let hn = endpoints::item_web(item.id);
    let url = item.url.clone().unwrap_or_else(|| hn.clone());
    let site = item.url.as_deref().and_then(|u| url::Url::parse(u).ok()?.host_str().map(|h| h.trim_start_matches("www.").to_string())).unwrap_or_default();
    let values = [item.title().to_string(), url, hn, site, item.author().to_string(), item.score.to_string(), item.descendants.to_string(), item.id.to_string()];
    PLACEHOLDERS.iter().zip(values).fold(line.to_string(), |out, ((key, _), value)| out.replace(key, &value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_become_the_story() {
        let item =
            Item { id: 7, title: Some("Pebble".into()), url: Some("https://www.pebble.dev/x".into()), by: Some("ferro".into()), score: 42, descendants: 3, ..Item::default() };
        assert_eq!(fill("- [{title}]({url}) · {points} pts on {site} by {author}", &item), "- [Pebble](https://www.pebble.dev/x) · 42 pts on pebble.dev by ferro");
        assert_eq!(fill("{hn} {comments} {id}", &item), "https://news.ycombinator.com/item?id=7 3 7");
        let ask = Item { id: 8, title: Some("Ask HN: why?".into()), ..Item::default() };
        assert_eq!(fill("{title} {url}", &ask), "Ask HN: why? https://news.ycombinator.com/item?id=8");
    }
}
