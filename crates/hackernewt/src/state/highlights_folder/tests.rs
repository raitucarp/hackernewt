use super::*;

fn kept(id: u64, item: u64, title: &str, quote: &str, note: &str) -> Highlight {
    Highlight { id, item, by: "mirelle".into(), title: title.into(), quote: quote.into(), note: note.into(), added: 1_700_000_000, article: false, tags: Vec::new() }
}

#[test]
fn one_file_per_story_oldest_first() {
    // Newest first, as the list is kept.
    let list = vec![
        kept(3, 12, "Show HN: Driftwood", "Second.", ""),
        kept(2, 30, "A/B tests: why?", "Maybe.", "Ask the team"),
        kept(1, 11, "Show HN: Driftwood", "First.", "Plain files"),
    ];
    let files = files(&list);
    let names: Vec<&str> = files.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["A-B tests- why-.md", "Show HN- Driftwood.md"]);
    let driftwood = &files[1].1;
    assert!(driftwood.starts_with("# Show HN: Driftwood\n\n> First.\n\n— mirelle · [on Hacker News](https://news.ycombinator.com/item?id=11) · "), "{driftwood}");
    assert!(driftwood.find("First.").unwrap() < driftwood.find("Second.").unwrap());
    assert!(driftwood.contains("\nPlain files\n"));
    assert_eq!(file_name("  ...  "), "Untitled.md");
}

#[test]
fn rewrites_and_deletes_only_its_own_files() {
    let dir = tempfile::tempdir().expect("dir");
    std::fs::write(dir.path().join("mine.md"), "not from HackerNewt").expect("write");
    let first = vec![("A.md".to_string(), "a".to_string()), ("B.md".to_string(), "b".to_string())];
    assert_eq!(write_all(dir.path(), &first).expect("first"), 2);
    let second = vec![("A.md".to_string(), "a2".to_string())];
    write_all(dir.path(), &second).expect("second");
    assert_eq!(std::fs::read_to_string(dir.path().join("A.md")).expect("A"), "a2");
    assert!(!dir.path().join("B.md").exists());
    assert!(dir.path().join("mine.md").exists());
}

#[test]
fn a_file_per_tag_links_back_to_the_story() {
    let mut a = kept(2, 12, "Show HN: Driftwood", "Plain files win.", "");
    a.tags = vec!["sync".into(), "notes".into()];
    let mut b = kept(1, 30, "Ask HN: Notes?", "Paper.", "");
    b.tags = vec!["notes".into()];
    let files = files(&[a, b]);
    let names: Vec<&str> = files.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["Ask HN- Notes-.md", "Show HN- Driftwood.md", "Tags/notes.md", "Tags/sync.md"]);
    assert!(files[1].1.contains("\n#sync #notes\n"));
    assert!(files[2].1.starts_with("# #notes\n\n2 passages\n"));
    assert!(files[2].1.contains("— mirelle in [[Show HN- Driftwood]] · [on Hacker News](https://news.ycombinator.com/item?id=12)"));
    assert!(tags::ours("Tags/notes.md") && tags::ours("A.md") && !tags::ours("Other/x.md") && !tags::ours("Tags/../x.md"));
}
