use super::*;

fn hit(id: &str, text: &str) -> SearchHit {
    SearchHit { object_id: id.into(), comment_text: Some(text.into()), author: Some("ann".into()), story_title: Some("A story".into()), created_at_i: 100, ..SearchHit::default() }
}

#[test]
fn mentions_need_the_whole_word() {
    let m = mention(&hit("7", "<p>I switched to <i>Driftwood</i> last year."), "driftwood").unwrap();
    assert_eq!((m.id, m.by.as_str(), m.story.as_str(), m.text.as_str()), (7, "ann", "A story", "I switched to Driftwood last year."));
    assert!(mention(&hit("8", "Driftwoods everywhere"), "driftwood").is_none());
    assert!(mention(&SearchHit { object_id: "9".into(), ..SearchHit::default() }, "driftwood").is_none());
}

#[test]
fn many_mentions_become_one_notification() {
    let m = |id: ItemId| Mention { id, word: "kelp".into(), by: format!("u{id}"), story: "S".into(), text: "about kelp".into(), time: id as i64 };
    let one = compose(&[m(2), m(1)]);
    assert_eq!(one.iter().map(|n| n.tag.to_string()).collect::<Vec<_>>(), ["mention-1", "mention-2"], "newest on top");
    assert_eq!(one[1].title.as_ref(), "u2 mentioned \u{201c}kelp\u{201d}");
    let many = compose(&[m(5), m(4), m(3), m(2)]);
    assert_eq!((many.len(), many[0].title.as_ref(), many[0].body.as_ref()), (1, "4 new mentions", "Newest: u5 in S"));
    assert_eq!(route("mention-5"), Some(Route::Item(5)));
}
