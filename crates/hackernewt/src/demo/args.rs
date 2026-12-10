//! Demo mode's command line and the fixture's `app` section.

use std::path::{Path, PathBuf};

use hn_api::{ItemId, StoryList};
use serde::Deserialize;

use super::Demo;
use crate::state::Route;
use crate::state::settings_tab::SettingsTab;

/// Where the demo opens.
#[derive(Debug, Clone, PartialEq)]
pub enum Open {
    Route(Route),
    Settings(SettingsTab),
}

pub(super) fn parse(args: impl Iterator<Item = String>) -> Option<Result<Demo, String>> {
    let args: Vec<String> = args.collect();
    let at = args.iter().position(|a| a == "--demo")?;
    Some(read(&args, at))
}

fn read(args: &[String], at: usize) -> Result<Demo, String> {
    let value = |flag: &str| -> Result<Option<String>, String> {
        match args.iter().position(|a| a == flag) {
            Some(i) => args.get(i + 1).cloned().map(Some).ok_or_else(|| format!("{flag} needs a value")),
            None => Ok(None),
        }
    };
    let fixture = args.get(at + 1).map(PathBuf::from).ok_or("--demo needs the fixture file")?;
    let open = value("--open")?.map(|w| open(&w)).transpose()?;
    let json = value("--json")?.map(|id| id.parse::<ItemId>().map_err(|_| format!("--json needs an item id, not {id:?}"))).transpose()?;
    let size = value("--size")?.map(|s| size(&s)).transpose()?;
    Ok(Demo {
        fixture,
        open,
        theme: value("--theme")?,
        search: value("--search")?,
        find: value("--find")?,
        signed_in: value("--as")?,
        palette: value("--palette")?,
        json,
        size,
        offline: args.iter().any(|a| a == "--offline"),
        ..Demo::default()
    })
}

fn open(what: &str) -> Result<Open, String> {
    let (kind, arg) = what.split_once(':').unwrap_or((what, ""));
    let route = match (kind, arg) {
        ("feed", id) if id.starts_with("feed-") => Route::Custom(id.to_string()),
        ("feed", list) => Route::Feed(feed(list).ok_or_else(|| format!("unknown feed {list:?}"))?),
        ("item", id) => Route::Item(id.parse().map_err(|_| format!("item:{id} is not an id"))?),
        ("user", name) if !name.is_empty() => Route::User(name.to_string()),
        ("domain", host) if !host.is_empty() => Route::Domain(host.to_string()),
        ("saved", "") => Route::Saved(None),
        ("saved", collection) => Route::Saved(Some(collection.to_string())),
        ("inbox", "") => Route::Inbox,
        ("profiles", "") => Route::Profiles,
        ("live", "") => Route::Live,
        ("following", "") => Route::Following,
        ("rising", "") => Route::Rising,
        ("digest", "") => Route::Digest,
        ("watching", "") => Route::Watching,
        ("history", "") => Route::History,
        ("highlights", "") => Route::Highlights,
        ("hiring", "") => Route::Hiring,
        // `past:` is yesterday, `past:7` a week ago, `past:2024-03-04` that day.
        ("past", day) => Route::Past(past_day(day).ok_or_else(|| format!("past:{day} is not a day"))?),
        ("submit", "") => Route::Submit,
        ("settings", tab) => return tab_named(tab).map(Open::Settings).ok_or_else(|| format!("unknown settings tab {tab:?}")),
        _ => return Err(format!("cannot open {what:?}")),
    };
    Ok(Open::Route(route))
}

fn past_day(day: &str) -> Option<jiff::civil::Date> {
    let back = if day.is_empty() { Some(1) } else { day.parse::<i64>().ok() };
    let today = jiff::ZonedDateTime::now().date();
    match back {
        Some(n) => today.checked_sub(jiff::Span::new().days(n)).ok(),
        None => day.parse().ok(),
    }
}

fn feed(name: &str) -> Option<StoryList> {
    Some(match name {
        "top" | "" => StoryList::Top,
        "new" => StoryList::New,
        "best" => StoryList::Best,
        "ask" => StoryList::Ask,
        "show" => StoryList::Show,
        "jobs" => StoryList::Job,
        _ => return None,
    })
}

fn tab_named(name: &str) -> Option<SettingsTab> {
    SettingsTab::ALL.into_iter().find(|tab| format!("{tab:?}").eq_ignore_ascii_case(name) || (name.is_empty() && *tab == SettingsTab::default()))
}

fn size(text: &str) -> Result<(f32, f32), String> {
    let (w, h) = text.split_once('x').ok_or_else(|| format!("--size wants WxH, not {text:?}"))?;
    let px = |n: &str| n.trim().parse::<f32>().map_err(|_| format!("--size wants WxH, not {text:?}"));
    Ok((px(w)?, px(h)?))
}

/// The fixture's `app` section: what to bookmark, whose replies to watch.
#[derive(Debug, Default, Deserialize)]
pub(super) struct Seed {
    #[serde(default)]
    pub saved: Vec<ItemId>,
    pub inbox: Option<String>,
    /// People to follow.
    #[serde(default)]
    pub following: Vec<String>,
    /// How many of each followed person's newest posts start out as new.
    #[serde(default)]
    pub following_new: usize,
    /// Stories to watch, each with how many of its comments start out unread.
    #[serde(default)]
    pub watching: Vec<WatchSeed>,
    /// Stories read before, each with how many of its newest comments came
    /// after that visit.
    #[serde(default)]
    pub visited: Vec<WatchSeed>,
    /// What to mute and highlight.
    #[serde(default)]
    pub filters: crate::state::filters::Lists,
    /// Searches run before, newest first.
    #[serde(default)]
    pub recent_searches: Vec<String>,
    /// Notes on saved posts, by id.
    #[serde(default)]
    pub notes: std::collections::BTreeMap<ItemId, String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct WatchSeed {
    pub id: ItemId,
    #[serde(default)]
    pub new: i64,
    /// For a visit: how long ago, as "5h" or "3d", instead of just before
    /// its `new` newest comments.
    #[serde(default)]
    pub ago: Option<String>,
}

/// The fixture's `app` section as written, for features that read their
/// own key from it (`resume`, `people_notes`, ...).
pub(super) fn raw(fixture: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(fixture).unwrap_or_default();
    serde_json::from_str::<serde_json::Value>(&text).ok().and_then(|v| v.get("app").cloned()).unwrap_or_default()
}

pub(super) fn seed(fixture: &Path) -> Result<Seed, String> {
    #[derive(Deserialize)]
    struct File {
        #[serde(default)]
        app: Seed,
    }
    let text = std::fs::read_to_string(fixture).map_err(|err| format!("{}: {err}", fixture.display()))?;
    serde_json::from_str::<File>(&text).map(|f| f.app).map_err(|err| format!("{}: {err}", fixture.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo(line: &str) -> Option<Result<Demo, String>> {
        parse(line.split_whitespace().map(String::from))
    }

    #[test]
    fn only_with_demo() {
        assert!(demo("--open saved").is_none());
        let d = demo("--demo f.json --open domain:example.com --json 42 --size 1584x984").unwrap().unwrap();
        assert!(!d.offline && demo("--demo f.json --offline").unwrap().unwrap().offline);
        assert_eq!(d.fixture, PathBuf::from("f.json"));
        assert_eq!(d.open, Some(Open::Route(Route::Domain("example.com".into()))));
        assert_eq!((d.json, d.size), (Some(42), Some((1584., 984.))));
    }

    #[test]
    fn where_to_open() {
        assert_eq!(open("feed:jobs"), Ok(Open::Route(Route::Feed(StoryList::Job))));
        assert_eq!(open("settings:data"), Ok(Open::Settings(SettingsTab::Data)));
        assert_eq!(open("inbox"), Ok(Open::Route(Route::Inbox)));
        assert_eq!(open("live"), Ok(Open::Route(Route::Live)));
        assert!(open("settings:nope").is_err());
        assert!(open("item:x").is_err());
        assert!(demo("--demo f.json --size big").unwrap().is_err());
        assert!(demo("--demo").unwrap().is_err());
    }
}
