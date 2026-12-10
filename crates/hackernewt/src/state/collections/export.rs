//! Collections written out for other apps: Markdown to read or paste into
//! notes, JSON to process. A bookmark brings what HackerNewt knows of its
//! item: link, points and comments for a story, the text for a comment.

use hn_api::{Item, endpoints};
use serde::Serialize;

use super::model::Bookmark;
use crate::util::{html, time};

/// One bookmark as exported.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Entry {
    pub id: u64,
    pub title: String,
    pub by: String,
    /// The article, for stories with a link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    pub hn: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<i64>,
    /// A comment's (or Ask HN's) text, as plain text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Your note on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Your tags on it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    pub saved: String,
}

impl Entry {
    /// `mark`, filled in from `item` when HackerNewt has it.
    pub fn of(mark: &Bookmark, item: Option<&Item>) -> Self {
        let comment = item.is_some_and(Item::is_comment);
        let title = item.and_then(|i| i.title.clone()).filter(|t| !t.is_empty()).unwrap_or_else(|| mark.title.clone());
        Self {
            id: mark.id,
            title: if title.is_empty() { format!("#{}", mark.id) } else { title },
            by: item.map_or(mark.by.clone(), |i| i.author().to_string()),
            url: item.and_then(|i| i.url.clone()),
            hn: endpoints::item_web(mark.id),
            points: item.filter(|_| !comment).map(|i| i.score),
            comments: item.filter(|_| !comment).map(|i| i.descendants),
            text: item.and_then(|i| i.text.as_deref()).map(html::plain).filter(|t| !t.is_empty()),
            note: None,
            tags: Vec::new(),
            saved: time::day(mark.added),
        }
    }

    /// With your note on it.
    pub fn noted(self, note: Option<&str>) -> Self {
        Self { note: note.map(str::to_string), ..self }
    }

    /// With your tags on it.
    pub fn tagged(self, tags: &[String]) -> Self {
        Self { tags: tags.to_vec(), ..self }
    }
}

/// A collection's name and entries, newest first.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Section {
    pub name: String,
    pub items: Vec<Entry>,
}

pub fn json(sections: &[Section]) -> String {
    serde_json::to_string_pretty(sections).unwrap_or_default()
}

/// `sections` as Markdown, with a heading per collection when there are several.
pub fn markdown(title: &str, sections: &[Section], today: &str) -> String {
    let count: usize = sections.iter().map(|s| s.items.len()).sum();
    let mut out = format!("# {title}\n\nExported from HackerNewt on {today}: {count} {}.\n", crate::util::format::noun(count, "bookmark", "bookmarks"));
    for section in sections {
        if sections.len() > 1 {
            out.push_str(&format!("\n## {}\n", section.name));
        }
        out.push('\n');
        if section.items.is_empty() {
            out.push_str("Nothing saved here yet.\n");
        }
        for e in &section.items {
            out.push_str(&line(e));
        }
    }
    out
}

fn line(e: &Entry) -> String {
    let head = match &e.url {
        Some(url) => format!("- [{}]({url}) ([discussion]({}))", e.title, e.hn),
        None => format!("- [{}]({})", e.title, e.hn),
    };
    let mut facts = Vec::new();
    if let Some(points) = e.points {
        facts.push(format!("{points} points"));
    }
    if let Some(comments) = e.comments {
        facts.push(format!("{comments} comments"));
    }
    facts.push(format!("by {}", e.by));
    facts.push(format!("saved {}", e.saved));
    let mut out = format!("{head}\n  {}\n", facts.join(" · "));
    if let Some(note) = &e.note {
        out.push_str(&format!("  Note: {note}\n"));
    }
    if !e.tags.is_empty() {
        out.push_str(&format!("  Tags: {}\n", e.tags.iter().map(|t| format!("#{t}")).collect::<Vec<_>>().join(" ")));
    }
    if let Some(text) = &e.text {
        let quoted: Vec<String> = text.lines().filter(|l| !l.trim().is_empty()).map(|l| format!("  > {l}")).collect();
        out.push_str(&format!("{}\n", quoted.join("\n  >\n")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use hn_api::ItemKind;

    fn mark(id: u64) -> Bookmark {
        Bookmark { id, added: 1_765_000_000, title: "Saved title".into(), by: "ann".into() }
    }

    #[test]
    fn stories_link_out_and_count() {
        let story = Item {
            id: 1,
            kind: ItemKind::Story,
            title: Some("Kettle".into()),
            by: Some("bo".into()),
            url: Some("https://k.example".into()),
            score: 42,
            descendants: 7,
            ..Item::default()
        };
        let md = markdown("Saved", &[Section { name: "Saved".into(), items: vec![Entry::of(&mark(1), Some(&story))] }], "2025-12-06");
        assert_eq!(
            md,
            "# Saved\n\nExported from HackerNewt on 2025-12-06: 1 bookmark.\n\n- [Kettle](https://k.example) ([discussion](https://news.ycombinator.com/item?id=1))\n  42 points · 7 comments · by bo · saved 2025-12-06\n"
        );
    }

    #[test]
    fn comments_quote_their_text_and_unknown_items_keep_the_saved_title() {
        let comment = Item { id: 2, kind: ItemKind::Comment, by: Some("cy".into()), text: Some("One<p>Two".into()), ..Item::default() };
        let entries = vec![Entry::of(&mark(2), Some(&comment)).noted(Some("Quote this")).tagged(&["rust".into()]), Entry::of(&mark(3), None)];
        let md = markdown("All", &[Section { name: "Saved".into(), items: entries.clone() }, Section { name: "Empty".into(), items: vec![] }], "2025-12-06");
        assert!(
            md.contains(
                "## Saved\n\n- [Saved title](https://news.ycombinator.com/item?id=2)\n  by cy · saved 2025-12-06\n  Note: Quote this\n  Tags: #rust\n  > One\n  >\n  > Two\n"
            ),
            "{md}"
        );
        assert!(md.contains("- [Saved title](https://news.ycombinator.com/item?id=3)\n  by ann"), "{md}");
        assert!(md.contains("## Empty\n\nNothing saved here yet.\n"), "{md}");
        let json = json(&[Section { name: "Saved".into(), items: entries }]);
        assert!(json.contains(r#""text": "One\n\nTwo""#), "{json}");
        assert!(!json.contains("\"points\""), "{json}");
        assert!(json.contains(r#""note": "Quote this""#), "{json}");
    }
}
