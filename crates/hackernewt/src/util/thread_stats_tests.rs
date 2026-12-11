use super::*;

fn comment(id: ItemId, parent: ItemId, by: &str, minutes: i64, text: &str) -> Item {
    Item { id, parent: Some(parent), by: Some(by.into()), time: minutes * 60, text: Some(text.into()), ..Item::default() }
}

#[test]
fn a_thread_sums_up() {
    let root = Item { id: 1, time: 0, ..Item::default() };
    let all = [
        comment(2, 1, "ana", 5, r#"See <a href="https:&#x2F;&#x2F;a.dev&#x2F;x">a.dev</a> and <a href="https://a.dev/x">again</a>"#),
        comment(3, 2, "bo", 70, "No."),
        comment(4, 3, "ana", 80, r#"Yes: <a href="https://a.dev/x">here</a>"#),
        comment(5, 1, "cy", 130, r#"<a href="https://b.org">b</a>"#),
        Item { id: 6, parent: Some(1), deleted: true, ..Item::default() },
    ];
    let refs: Vec<&Item> = all.iter().collect();
    let g = of(&root, &refs);
    assert_eq!((g.comments, g.people, g.deepest), (4, 3, 3));
    assert_eq!(g.busiest[0], ("ana".to_string(), 2));
    assert_eq!(g.drew.iter().map(|d| (d.id, d.replies)).collect::<Vec<_>>(), [(2, 2), (3, 1)]);
    assert_eq!(g.hours, [1, 2, 1, 0, 0, 0]);
    assert_eq!(g.peak, Some((1, 2)));
    assert_eq!(g.links.len(), 2);
    assert_eq!((g.links[0].url.as_str(), g.links[0].times, g.links[0].by.as_str()), ("https://a.dev/x", 2, "ana"));
}

#[test]
fn an_empty_thread_has_no_peak() {
    let g = of(&Item { id: 1, ..Item::default() }, &[]);
    assert_eq!((g.comments, g.peak, g.deepest, g.hours.len()), (0, None, 0, 6));
}
