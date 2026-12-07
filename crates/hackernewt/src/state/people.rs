//! Sorting and filtering the Profile Updates page. The choice is kept in
//! preferences; the work is plain functions over names and profiles, so the
//! page stays a view and the rules are testable.

use std::collections::HashSet;

use gpui_kit::App;
use hn_api::User;
use serde::{Deserialize, Serialize};

use super::{AppState, account, collections, inbox};

/// Accounts younger than this count as new.
const NEW_ACCOUNT: i64 = 365 * 86_400;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sort {
    /// As HN reports them, most recently changed first.
    #[default]
    Latest,
    Karma,
    /// Youngest accounts first.
    Newest,
    Oldest,
}

impl Sort {
    pub const ALL: [Sort; 4] = [Sort::Latest, Sort::Karma, Sort::Newest, Sort::Oldest];

    pub fn label(self) -> &'static str {
        match self {
            Sort::Latest => "Latest",
            Sort::Karma => "Karma",
            Sort::Newest => "Newest accounts",
            Sort::Oldest => "Oldest accounts",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Show {
    #[default]
    Everyone,
    /// You, people who replied to you, and authors of posts you saved.
    Known,
    /// People you follow.
    Followed,
    /// Profiles with an about text.
    About,
    /// Accounts made in the last year.
    New,
}

impl Show {
    pub const ALL: [Show; 5] = [Show::Everyone, Show::Followed, Show::Known, Show::About, Show::New];

    pub fn label(self) -> &'static str {
        match self {
            Show::Everyone => "Everyone",
            Show::Known => "People you know",
            Show::Followed => "Only people you follow, from the Following page",
            Show::About => "Wrote an about",
            Show::New => "New accounts",
        }
    }

    /// What the filter means, for its tooltip.
    pub fn hint(self) -> &'static str {
        match self {
            Show::Everyone => "Every profile that changed lately",
            Show::Known => "You, people who replied to you, and authors of posts you saved",
            Show::Followed => "Only people you follow, from the Following page",
            Show::About => "Profiles with an about text",
            Show::New => "Accounts made in the last year",
        }
    }

    /// When nothing matches.
    pub fn empty(self) -> &'static str {
        match self {
            Show::Everyone => "Waiting for profiles to change…",
            Show::Known => "Nobody you know changed their profile lately. People you know are you, people who replied to you, and authors of posts you saved.",
            Show::Followed => "Nobody you follow changed their profile lately. Follow people from their profile or a post's right-click menu.",
            Show::About => "None of these profiles has an about text yet.",
            Show::New => "No accounts from the last year changed lately.",
        }
    }
}

/// How the page arranges profiles.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct People {
    pub sort: Sort,
    pub show: Show,
}

/// Whether `name` passes `show`. Profiles still loading pass only the
/// filters that need no profile.
pub fn matches(show: Show, name: &str, user: Option<&User>, circles: &Circles, now: i64) -> bool {
    match show {
        Show::Everyone => true,
        Show::Known => circles.known.contains(name),
        Show::Followed => circles.followed.contains(name),
        Show::About => user.is_some_and(|u| u.about.as_deref().is_some_and(|a| !a.trim().is_empty())),
        Show::New => user.is_some_and(|u| u.created > 0 && now - u.created < NEW_ACCOUNT),
    }
}

/// `names` filtered by `show` and ordered by `sort`. Profiles still loading
/// keep their place at the end; ties keep HN's order.
pub fn arrange<'a>(names: &[String], user: impl Fn(&str) -> Option<&'a User>, circles: &Circles, people: People, now: i64) -> Vec<String> {
    let mut picked: Vec<(&String, Option<&User>)> = names.iter().map(|n| (n, user(n))).filter(|(n, u)| matches(people.show, n, *u, circles, now)).collect();
    let key = |u: &User| match people.sort {
        Sort::Latest => 0,
        Sort::Karma => -u.karma,
        Sort::Newest => -u.created,
        Sort::Oldest => u.created,
    };
    if people.sort != Sort::Latest {
        picked.sort_by_key(|(_, u)| u.map_or((1, 0), |u| (0, key(u))));
    }
    picked.into_iter().map(|(n, _)| n.clone()).collect()
}

/// The groups of people the filters pick from.
#[derive(Debug, Default)]
pub struct Circles {
    /// You, people who replied to you, and authors of posts you saved.
    pub known: HashSet<String>,
    pub followed: HashSet<String>,
}

impl Circles {
    pub fn of(cx: &App) -> Self {
        Self { known: known(cx), followed: super::follows::list(cx).names().into_iter().collect() }
    }
}

/// You, people who replied to you, and authors of posts you saved.
pub fn known(cx: &App) -> HashSet<String> {
    let mut known: HashSet<String> = collections::library(cx).all().into_iter().map(|b| b.by).filter(|by| !by.is_empty()).collect();
    known.extend(account::user(cx));
    known.extend(inbox::name(cx));
    let items = AppState::items(cx).read(cx);
    known.extend(inbox::replies(cx).into_iter().filter_map(|id| items.get(id)?.by.clone()));
    known
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(id: &str, karma: i64, created: i64, about: Option<&str>) -> User {
        User { id: id.into(), karma, created, about: about.map(Into::into), submitted: Vec::new() }
    }

    #[test]
    fn filters_and_sorts_keep_loading_profiles_last() {
        let now = 1_000 * 86_400;
        let users = [user("ann", 50, now - 30 * 86_400, Some("hi")), user("bo", 900, now - 900 * 86_400, None), user("cy", 300, now - 2_000 * 86_400, Some(" "))];
        let names: Vec<String> = ["ann", "zed", "bo", "cy"].map(String::from).to_vec();
        let lookup = |n: &str| users.iter().find(|u| u.id == n);
        let circles = Circles { known: HashSet::from(["bo".to_string(), "zed".to_string()]), followed: HashSet::from(["cy".to_string()]) };
        let run = |sort, show| arrange(&names, lookup, &circles, People { sort, show }, now);
        assert_eq!(run(Sort::Latest, Show::Everyone), ["ann", "zed", "bo", "cy"]);
        assert_eq!(run(Sort::Karma, Show::Everyone), ["bo", "cy", "ann", "zed"]);
        assert_eq!(run(Sort::Newest, Show::Everyone), ["ann", "bo", "cy", "zed"]);
        assert_eq!(run(Sort::Oldest, Show::Everyone), ["cy", "bo", "ann", "zed"]);
        assert_eq!(run(Sort::Latest, Show::Known), ["zed", "bo"]);
        assert_eq!(run(Sort::Latest, Show::Followed), ["cy"]);
        assert_eq!(run(Sort::Latest, Show::About), ["ann"]);
        assert_eq!(run(Sort::Karma, Show::New), ["ann"]);
    }
}
