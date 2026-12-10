//! Demo data served in place of the network, for screenshots and demos.
//!
//! An [`HnClient`](crate::HnClient) built with a fixture answers every
//! Firebase, Algolia and release request from one JSON file, and link
//! previews and site icons from files next to it. Only DiceBear avatars
//! still come from the network: they are drawn from the username alone, so
//! they never change. See `docs/demo/README.md` for the file format.

mod source;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::endpoints::{ALGOLIA_BASE, FIREBASE_BASE};
use crate::model::{Item, ItemId, ItemKind, User};

/// How many recent items and people the live columns are given.
const LIVE_ITEMS: usize = 40;
const LIVE_PROFILES: usize = 20;
/// Update feeds asked for with [`EARLY`] leave out this many of the newest
/// entries, so a demo can show updates arriving after the first batch.
const HELD_BACK: usize = 6;
/// Suffix asking an update feed for its earlier state (see [`HELD_BACK`]).
pub const EARLY: &str = "?early";
/// Hosts still reached over the network in demo mode.
const PASS_THROUGH: &[&str] = &["api.dicebear.com"];

#[derive(Debug, thiserror::Error)]
pub enum FixtureError {
    #[error("cannot read the fixture: {0}")]
    Io(#[from] std::io::Error),
    #[error("the fixture is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("the fixture is not valid: {0}")]
    Invalid(String),
}

/// Everything the demo serves, ready to answer requests.
#[derive(Debug, Default)]
pub struct Fixture {
    items: Vec<Item>,
    by_id: HashMap<ItemId, Item>,
    users: HashMap<String, User>,
    lists: HashMap<&'static str, Vec<ItemId>>,
    pages: HashMap<String, String>,
    files: HashMap<String, PathBuf>,
    json: HashMap<String, Value>,
}

impl Fixture {
    /// Read `path`; times in it count back from now.
    pub fn load(path: &Path) -> Result<Self, FixtureError> {
        let text = std::fs::read_to_string(path)?;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or_default();
        Self::parse(&text, path.parent().unwrap_or(Path::new(".")), now)
    }

    /// Build from the fixture's text; files are looked up in `dir`.
    pub fn parse(text: &str, dir: &Path, now: i64) -> Result<Self, FixtureError> {
        let source: source::Source = serde_json::from_str(text)?;
        let items = source::items(&source.stories, now).map_err(FixtureError::Invalid)?;
        let users = source::users(&source.users, &items, now).map_err(FixtureError::Invalid)?;
        let archived: std::collections::HashSet<ItemId> = source.stories.iter().filter(|s| s.archive).map(|s| s.id).collect();
        let mut fixture = Self { lists: lists(&items, &archived), users, json: source.json, ..Self::default() };
        for (url, preview) in source.previews {
            let host = url::Url::parse(&url).ok().and_then(|u| u.host_str().map(String::from)).unwrap_or_default();
            let image = preview.image.map(|file| {
                let src = format!("https://{host}/.demo/{file}");
                fixture.files.insert(src.clone(), dir.join(file));
                src
            });
            let body = preview.article.and_then(|file| std::fs::read_to_string(dir.join(file)).ok()).unwrap_or_default();
            fixture.pages.insert(
                url,
                page(&preview.title, preview.description.as_deref(), image.as_deref(), preview.site.as_deref())
                    .replace("</head></html>", &format!("</head><body>{body}</body></html>")),
            );
        }
        for (host, file) in source.icons {
            fixture.files.insert(format!("https://{host}/favicon.ico"), dir.join(file));
        }
        fixture.by_id = items.iter().map(|item| (item.id, item.clone())).collect();
        fixture.items = items;
        Ok(fixture)
    }

    /// The JSON body for `url`; `None` answers `null` (unknown or missing).
    pub fn get_json(&self, url: &str) -> Option<Value> {
        if let Some(path) = url.strip_prefix(FIREBASE_BASE) {
            return match path.strip_suffix(EARLY) {
                Some(path) if path.contains("/updates/") => self.firebase(path).map(|v| json!(v.as_array().map(|a| &a[HELD_BACK.min(a.len())..]).unwrap_or_default())),
                Some(_) => None,
                None => self.firebase(path),
            };
        }
        if url.starts_with(ALGOLIA_BASE) {
            return serde_json::to_value(crate::algolia::local::answer(url, &self.items, &self.by_id)).ok();
        }
        self.json.get(url).cloned()
    }

    /// Every story and comment, with times counted back from now.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The HTML of a page with a link preview.
    pub fn page(&self, url: &str) -> Option<&str> {
        self.pages.get(url).map(String::as_str)
    }

    /// The local file served for `url` (preview images, site icons).
    pub fn file(&self, url: &str) -> Option<&Path> {
        self.files.get(url).map(PathBuf::as_path)
    }

    /// Whether `url` may still go to the network.
    pub fn passes_through(url: &str) -> bool {
        url::Url::parse(url).ok().and_then(|u| u.host_str().map(|h| PASS_THROUGH.contains(&h))).unwrap_or(false)
    }

    fn firebase(&self, path: &str) -> Option<Value> {
        let path = path.strip_prefix('/')?.strip_suffix(".json")?;
        if let Some(id) = path.strip_prefix("item/") {
            return self.by_id.get(&id.parse().ok()?).and_then(|item| serde_json::to_value(item).ok());
        }
        if let Some(name) = path.strip_prefix("user/") {
            return self.users.get(name).and_then(|user| serde_json::to_value(user).ok());
        }
        let recent = || {
            let mut items: Vec<&Item> = self.items.iter().collect();
            items.sort_by_key(|item| std::cmp::Reverse(item.time));
            items
        };
        match path {
            "updates/items" => Some(json!(recent().iter().take(LIVE_ITEMS).map(|i| i.id).collect::<Vec<_>>())),
            "updates/profiles" => {
                let mut names: Vec<&str> = Vec::new();
                for item in recent() {
                    if !names.contains(&item.author()) && names.len() < LIVE_PROFILES {
                        names.push(item.author());
                    }
                }
                Some(json!(names))
            }
            "maxitem" => Some(json!(self.items.iter().map(|i| i.id).max().unwrap_or_default())),
            list => self.lists.get(list).map(|ids| json!(ids)),
        }
    }
}

/// The story lists: top in fixture order, the rest derived from it.
fn lists(items: &[Item], archived: &std::collections::HashSet<ItemId>) -> HashMap<&'static str, Vec<ItemId>> {
    let roots: Vec<&Item> = items.iter().filter(|i| i.parent.is_none() && i.kind != ItemKind::Pollopt && !archived.contains(&i.id)).collect();
    let ids = |pick: &dyn Fn(&Item) -> bool| roots.iter().filter(|i| pick(i)).map(|i| i.id).collect::<Vec<_>>();
    let story = |i: &Item| i.kind != ItemKind::Job;
    let mut new: Vec<&Item> = roots.iter().copied().filter(|i| story(i)).collect();
    new.sort_by_key(|i| std::cmp::Reverse(i.time));
    let mut best: Vec<&Item> = roots.iter().copied().filter(|i| story(i)).collect();
    best.sort_by_key(|i| std::cmp::Reverse(i.score));
    HashMap::from([
        ("topstories", ids(&story)),
        ("newstories", new.iter().map(|i| i.id).collect()),
        ("beststories", best.iter().map(|i| i.id).collect()),
        ("askstories", ids(&|i| i.title().starts_with("Ask HN"))),
        ("showstories", ids(&|i| i.title().starts_with("Show HN"))),
        ("jobstories", ids(&|i| i.kind == ItemKind::Job)),
    ])
}

/// A page whose OpenGraph tags describe the preview.
fn page(title: &str, description: Option<&str>, image: Option<&str>, site: Option<&str>) -> String {
    let meta = |property: &str, content: &str| format!(r#"<meta property="{property}" content="{}">"#, html_escape::encode_double_quoted_attribute(content));
    let mut html = String::from("<html><head>");
    html += &meta("og:title", title);
    for (property, content) in [("og:description", description), ("og:image", image), ("og:site_name", site)] {
        if let Some(content) = content {
            html += &meta(property, content);
        }
    }
    html + "</head></html>"
}
