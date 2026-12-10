//! What to mute and what to highlight: words in titles, sites and people.
//! A word matches whole words only, ignoring case ("rust" finds "Rust 2.0"
//! but not "trust"); a site matches itself and its subdomains; a person
//! matches their posts.

use hn_api::Item;
use serde::{Deserialize, Serialize};

/// The three kinds of rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Word,
    Site,
    Person,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Word, Kind::Site, Kind::Person];
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rules {
    #[serde(default)]
    pub words: Vec<String>,
    #[serde(default)]
    pub sites: Vec<String>,
    #[serde(default)]
    pub people: Vec<String>,
}

/// Tidy what someone typed: words lowercased, sites without scheme, `www.`
/// or path, people without `@`. `None` when nothing is left.
pub fn clean(kind: Kind, text: &str) -> Option<String> {
    let text = text.trim();
    let out = match kind {
        Kind::Word => text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase(),
        Kind::Site => {
            let host = text.split("://").last().unwrap_or(text);
            let host = host.split(['/', '?', '#']).next().unwrap_or_default().to_lowercase();
            host.strip_prefix("www.").unwrap_or(&host).to_string()
        }
        Kind::Person => text.trim_start_matches('@').to_string(),
    };
    (!out.is_empty()).then_some(out)
}

/// Whether `phrase` (lowercase) is in `title` as whole words.
pub fn has_words(title: &str, phrase: &str) -> bool {
    let title = title.to_lowercase();
    let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    title.match_indices(phrase).any(|(at, _)| !word(title[..at].chars().next_back()) && !word(title[at + phrase.len()..].chars().next()))
}

impl Rules {
    pub fn list(&self, kind: Kind) -> &Vec<String> {
        match kind {
            Kind::Word => &self.words,
            Kind::Site => &self.sites,
            Kind::Person => &self.people,
        }
    }

    pub fn list_mut(&mut self, kind: Kind) -> &mut Vec<String> {
        match kind {
            Kind::Word => &mut self.words,
            Kind::Site => &mut self.sites,
            Kind::Person => &mut self.people,
        }
    }

    pub fn is_empty(&self) -> bool {
        Kind::ALL.iter().all(|kind| self.list(*kind).is_empty())
    }

    /// Add `value` (already [`clean`]ed); false if it was there.
    pub fn add(&mut self, kind: Kind, value: String) -> bool {
        let list = self.list_mut(kind);
        if list.iter().any(|v| v.eq_ignore_ascii_case(&value)) {
            return false;
        }
        list.push(value);
        true
    }

    pub fn remove(&mut self, kind: Kind, value: &str) -> bool {
        let list = self.list_mut(kind);
        let before = list.len();
        list.retain(|v| v != value);
        list.len() != before
    }

    /// The first rule `item` matches, as shown to the reader: the word, the
    /// site or `@name`. Only posts with a title (stories, polls, jobs) match.
    pub fn find(&self, item: &Item) -> Option<String> {
        let title = item.title.as_deref().filter(|t| !t.is_empty())?;
        if let Some(word) = self.words.iter().find(|w| has_words(title, w)) {
            return Some(word.clone());
        }
        if let Some(domain) = item.domain().map(|d| d.to_lowercase()) {
            let domain = domain.strip_prefix("www.").unwrap_or(&domain).to_string();
            if let Some(site) = self.sites.iter().find(|s| domain == **s || domain.ends_with(&format!(".{s}"))) {
                return Some(site.clone());
            }
        }
        let by = item.by.as_deref()?;
        self.people.iter().find(|p| p.eq_ignore_ascii_case(by)).map(|p| format!("@{p}"))
    }

    /// The first rule a comment matches: a muted word in its text, or its
    /// author. Posts with a title never match here (see [`Rules::find`]).
    pub fn find_comment(&self, item: &Item) -> Option<String> {
        if item.title.as_deref().is_some_and(|t| !t.is_empty()) {
            return None;
        }
        let by = item.by.as_deref().unwrap_or_default();
        if let Some(person) = self.people.iter().find(|p| p.eq_ignore_ascii_case(by)) {
            return Some(format!("@{person}"));
        }
        let text = crate::util::html::plain(item.text.as_deref().unwrap_or_default());
        self.words.iter().find(|w| has_words(&text, w)).map(|w| format!("“{w}”"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(title: &str, url: &str, by: &str) -> Item {
        Item { id: 1, title: Some(title.into()), url: (!url.is_empty()).then(|| url.into()), by: Some(by.into()), ..Item::default() }
    }

    #[test]
    fn cleans_what_people_type() {
        assert_eq!(clean(Kind::Word, "  Large   Language "), Some("large language".into()));
        assert_eq!(clean(Kind::Site, "https://www.Example.com/a?b"), Some("example.com".into()));
        assert_eq!(clean(Kind::Person, "@pg"), Some("pg".into()));
        assert_eq!(clean(Kind::Site, " / "), None);
    }

    #[test]
    fn words_match_whole_words_sites_subdomains_people_names() {
        let rules = Rules { words: vec!["rust".into(), "large language".into()], sites: vec!["example.com".into()], people: vec!["Pg".into()] };
        assert_eq!(rules.find(&story("Rust 2.0 is out", "", "ann")), Some("rust".into()));
        assert_eq!(rules.find(&story("In trust we rust-proof", "", "ann")), Some("rust".into()));
        assert_eq!(rules.find(&story("Trust me", "", "ann")), None);
        assert_eq!(rules.find(&story("Large language models", "", "ann")), Some("large language".into()));
        assert_eq!(rules.find(&story("A post", "https://blog.example.com/x", "ann")), Some("example.com".into()));
        assert_eq!(rules.find(&story("A post", "https://notexample.com/x", "ann")), None);
        assert_eq!(rules.find(&story("A post", "", "pg")), Some("@Pg".into()));
        assert_eq!(rules.find(&Item { title: None, by: Some("pg".into()), ..Item::default() }), None, "comments never match");
    }

    #[test]
    fn comments_match_their_text_and_author() {
        let rules = Rules { words: vec!["crypto".into()], sites: vec![], people: vec!["troll".into()] };
        let comment = |text: &str, by: &str| Item { id: 2, text: Some(text.into()), by: Some(by.into()), ..Item::default() };
        assert_eq!(rules.find_comment(&comment("<p>All in on Crypto", "ann")), Some("“crypto”".into()));
        assert_eq!(rules.find_comment(&comment("Hello", "Troll")), Some("@troll".into()));
        assert_eq!(rules.find_comment(&comment("cryptography is fine", "ann")), None);
        assert_eq!(rules.find_comment(&story("crypto news", "", "ann")), None, "stories use find");
    }

    #[test]
    fn adds_once_and_removes() {
        let mut rules = Rules::default();
        assert!(rules.add(Kind::Word, "rust".into()));
        assert!(!rules.add(Kind::Word, "Rust".into()));
        assert!(rules.remove(Kind::Word, "rust"));
        assert!(rules.is_empty());
    }
}
