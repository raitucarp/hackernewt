//! A story about to be submitted: which kind, and the checks Hacker News
//! would make anyway, done first so the form can say what to fix. Ask HN
//! and Show HN titles get their prefix when it is missing.

use hn_api::ItemId;

/// What is being submitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    /// A link, with an optional note that becomes its first comment.
    #[default]
    Link,
    /// A question for discussion: no link.
    Ask,
    /// Something you made, with or without a link.
    Show,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Link, Kind::Ask, Kind::Show];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Link => "Link",
            Kind::Ask => "Ask HN",
            Kind::Show => "Show HN",
        }
    }

    fn prefix(self) -> Option<&'static str> {
        match self {
            Kind::Link => None,
            Kind::Ask => Some("Ask HN: "),
            Kind::Show => Some("Show HN: "),
        }
    }

    pub fn has_link(self) -> bool {
        self != Kind::Ask
    }
}

/// Hacker News's limit on titles.
pub const TITLE_MAX: usize = 80;

/// A checked submission, as it will be sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ready {
    pub title: String,
    pub url: String,
    pub text: String,
}

/// The title as it will be sent, prefix added.
pub fn full_title(kind: Kind, title: &str) -> String {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    match kind.prefix() {
        Some(prefix) if !title.to_ascii_lowercase().starts_with(&prefix.trim_end().to_ascii_lowercase()) && !title.is_empty() => format!("{prefix}{title}"),
        _ => title,
    }
}

fn link_ok(url: &str) -> bool {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"));
    rest.and_then(|r| r.split(['/', '?', '#']).next()).is_some_and(|host| host.contains('.') && !host.contains(' '))
}

/// Check what was typed; `Err` says what to fix.
pub fn check(kind: Kind, title: &str, url: &str, text: &str) -> Result<Ready, String> {
    let title = full_title(kind, title);
    let (url, text) = (if kind.has_link() { url.trim() } else { "" }, text.trim());
    if title.is_empty() {
        return Err("Give it a title.".into());
    }
    let length = title.chars().count();
    if length > TITLE_MAX {
        return Err(format!("The title is {length} characters; Hacker News allows {TITLE_MAX}."));
    }
    if kind == Kind::Link && url.is_empty() {
        return Err("Add the link, or choose Ask HN for a question.".into());
    }
    if !url.is_empty() && !link_ok(url) {
        return Err("The link should start with https:// or http://.".into());
    }
    if kind == Kind::Ask && text.is_empty() && title.chars().count() <= "Ask HN: ".len() {
        return Err("Ask your question in the title.".into());
    }
    Ok(Ready { title, url: url.to_string(), text: text.to_string() })
}

/// What happened, for the form to say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Posted,
    Existing(ItemId),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes_ask_and_show_once() {
        assert_eq!(full_title(Kind::Ask, "Do you still write  design docs?"), "Ask HN: Do you still write design docs?");
        assert_eq!(full_title(Kind::Ask, "ask hn: already there"), "ask hn: already there");
        assert_eq!(full_title(Kind::Show, "Pebble – a tiny profiler"), "Show HN: Pebble – a tiny profiler");
        assert_eq!(full_title(Kind::Link, "A field guide"), "A field guide");
    }

    #[test]
    fn says_what_to_fix() {
        assert!(check(Kind::Link, "", "https://a.dev", "").is_err());
        assert!(check(Kind::Link, "Title", "", "").unwrap_err().contains("Add the link"));
        assert!(check(Kind::Link, "Title", "a.dev/post", "").unwrap_err().contains("https://"));
        assert!(check(Kind::Link, &"x".repeat(81), "https://a.dev", "").unwrap_err().contains("81 characters"));
        let ready = check(Kind::Ask, "How do you keep notes?", "https://ignored.dev", " More here ").unwrap();
        assert_eq!(ready, Ready { title: "Ask HN: How do you keep notes?".into(), url: String::new(), text: "More here".into() });
        assert!(check(Kind::Show, "Kelp", "", "A visual diff").is_ok());
    }
}
