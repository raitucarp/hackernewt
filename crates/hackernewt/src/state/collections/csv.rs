//! Saved as a spreadsheet: an export whose file name ends in `.csv` writes
//! one row a bookmark (collection, id, title, by, link, Hacker News page,
//! day saved, tags, note), and an import reads that back, collections,
//! tags and notes included, to move Saved between computers.

use std::collections::BTreeMap;

use hn_api::ItemId;

use super::export::Section;
use super::import::Found;
use super::model::Bookmark;
use crate::util::format::{csv_field as field, csv_rows};

const HEAD: &str = "collection,id,title,by,url,hn,saved,tags,note";

/// The file for `sections`.
pub fn write(sections: &[Section]) -> String {
    let mut out = format!("{HEAD}\r\n");
    for section in sections {
        for e in &section.items {
            let tags = e.tags.join("; ");
            let cells = [
                field(&section.name),
                e.id.to_string(),
                field(&e.title),
                field(&e.by),
                field(e.url.as_deref().unwrap_or("")),
                e.hn.clone(),
                e.saved.clone(),
                field(&tags),
                field(e.note.as_deref().unwrap_or("")),
            ];
            out.push_str(&cells.join(","));
            out.push_str("\r\n");
        }
    }
    out
}

/// What a file [`write`] made holds, or `None` for any other text. Rows
/// keep the file's order, newest first, dated from `now` down.
pub fn read(text: &str, now: i64) -> Option<Found> {
    let rows = csv_rows(text.trim_start_matches('\u{feff}'));
    let head = rows.first()?;
    if head.join(",") != HEAD {
        return None;
    }
    let mut found = Found::default();
    let mut tags: BTreeMap<ItemId, Vec<String>> = BTreeMap::new();
    for (ix, row) in rows.iter().skip(1).enumerate() {
        let cell = |n: usize| row.get(n).map(|s| s.trim()).unwrap_or_default();
        let Ok(id) = cell(1).parse::<ItemId>() else { continue };
        let name = Some(cell(0)).filter(|n| !n.is_empty()).unwrap_or("Saved");
        let mark = Bookmark { id, added: now - ix as i64, title: cell(2).to_string(), by: cell(3).to_string() };
        match found.sections.iter_mut().find(|(n, _)| n == name) {
            Some((_, marks)) => marks.push(mark),
            None => found.sections.push((name.to_string(), vec![mark])),
        }
        let listed: Vec<String> = cell(7).split(';').map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect();
        if !listed.is_empty() {
            tags.insert(id, listed);
        }
        if !cell(8).is_empty() {
            found.notes.insert(id, cell(8).to_string());
        }
    }
    found.tags = tags;
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::super::export::{Entry, Section};

    #[test]
    fn reads_back_what_it_writes() {
        let entry = |id, tags: &[&str], note: Option<&str>| Entry {
            id,
            title: format!("Story, {id}"),
            by: "ada".into(),
            url: None,
            hn: format!("https://news.ycombinator.com/item?id={id}"),
            points: None,
            comments: None,
            text: None,
            note: note.map(String::from),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            saved: "2026-12-10".into(),
        };
        let sections = [Section { name: "Rust".into(), items: vec![entry(1, &["gpui", "ui"], Some("read \"twice\"")), entry(2, &[], None)] }];
        let found = super::read(&super::write(&sections), 100).expect("ours");
        assert_eq!(found.sections.len(), 1);
        let (name, marks) = &found.sections[0];
        assert_eq!((name.as_str(), marks.iter().map(|m| (m.id, m.added)).collect::<Vec<_>>()), ("Rust", vec![(1, 100), (2, 99)]));
        assert_eq!(marks[0].title, "Story, 1");
        assert_eq!(found.tags[&1], ["gpui", "ui"]);
        assert_eq!(found.notes[&1], "read \"twice\"");
        assert!(super::read("title,url\r\nx,y", 0).is_none());
    }
}
