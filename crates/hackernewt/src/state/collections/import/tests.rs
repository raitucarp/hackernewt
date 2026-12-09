use super::*;
use crate::state::collections::SAVED;
use crate::state::collections::export::{Entry, Section, json, markdown};

fn mark(id: ItemId, title: &str) -> Bookmark {
    Bookmark { id, added: 1_765_000_000, title: title.into(), by: "ann".into() }
}

fn sections() -> Vec<Section> {
    vec![
        Section { name: "Saved".into(), items: vec![Entry::of(&mark(1, "Kettle [beta]"), None).noted(Some("Buy one"))] },
        Section { name: "Rust".into(), items: vec![Entry::of(&mark(2, "Borrowing"), None), Entry::of(&mark(3, "Lifetimes"), None)] },
    ]
}

#[test]
fn reads_its_own_markdown_export() {
    let found = read(&markdown("All", &sections(), "2025-12-06"), 100);
    let names: Vec<_> = found.sections.iter().map(|(n, m)| (n.as_str(), m.iter().map(|b| b.id).collect::<Vec<_>>())).collect();
    assert_eq!(names, [("Saved", vec![1]), ("Rust", vec![2, 3])]);
    assert_eq!(found.sections[0].1[0].title, "Kettle [beta]");
    assert_eq!(found.sections[0].1[0].by, "ann");
    assert_eq!(found.notes.get(&1).map(String::as_str), Some("Buy one"));
}

#[test]
fn reads_its_own_json_export_and_collections_file() {
    let found = read(&json(&sections()), 100);
    assert_eq!(found.sections[1].1.iter().map(|b| (b.id, b.added)).collect::<Vec<_>>(), [(2, 100), (3, 99)]);
    assert_eq!(found.notes.get(&1).map(String::as_str), Some("Buy one"));
    let mut lib = Library::default();
    lib.import(found);
    let back = read(&serde_json::to_string(&lib).unwrap(), 0);
    assert_eq!(back.sections.len(), 2);
    assert_eq!(back.notes.len(), 1);
}

#[test]
fn plain_text_links_go_to_saved_and_imports_merge() {
    let text = "Worth reading: https://news.ycombinator.com/item?id=8863 and\n> quoted https://news.ycombinator.com/item?id=5\nitem?id=42, again item?id=8863";
    let found = read(text, 10);
    assert_eq!(found.sections.len(), 1);
    assert_eq!(found.sections[0].1.iter().map(|b| b.id).collect::<Vec<_>>(), [8863, 42]);
    let mut lib = Library::default();
    lib.toggle(SAVED, mark(42, "Known"));
    assert_eq!(lib.import(found), 1);
    assert_eq!(lib.get(SAVED).unwrap().items.len(), 2);
    assert_eq!(lib.import(read(text, 10)), 0);
    assert!(read("nothing here", 0).sections.is_empty());
}
