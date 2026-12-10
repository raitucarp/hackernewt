use std::path::Path;

use super::*;
use crate::algolia::{SearchQuery, SearchResponse, SearchSort, SearchTag};
use crate::endpoints;
use crate::model::StoryList;

const NOW: i64 = 2_000_000_000;

const TEXT: &str = r#"{
  "users": [{ "id": "ann", "karma": 4200, "joined": "3y", "about": "Builds things." }],
  "stories": [
    { "id": 10, "by": "ann", "ago": "5h", "title": "Show HN: A tiny editor", "url": "https://tiny.dev/post", "score": 90,
      "comments": [
        { "by": "bob", "ago": "4h", "text": "Nice work", "replies": [{ "by": "ann", "ago": "3h", "text": "Thanks!" }] },
        { "by": "cy", "ago": "1h", "text": "Does it handle large files?" }
      ] },
    { "id": 11, "by": "bob", "ago": "2h", "title": "Ask HN: Favourite editor?", "score": 300 },
    { "id": 12, "type": "job", "by": "jobs", "ago": "1d", "title": "Tiny (YC W25) Is Hiring Engineers", "url": "https://tiny.dev/jobs" }
  ],
  "previews": { "https://tiny.dev/post": { "title": "A tiny editor", "image": "media/tiny.png" } },
  "icons": { "tiny.dev": "media/tiny-icon.png" },
  "json": { "https://example.com/latest": { "tag_name": "v1.0.0" } }
}"#;

fn fixture() -> Fixture {
    Fixture::parse(TEXT, Path::new("demo"), NOW).unwrap()
}

fn item(fx: &Fixture, id: ItemId) -> Item {
    serde_json::from_value(fx.get_json(&endpoints::item(id)).unwrap()).unwrap()
}

#[test]
fn comments_get_ids_kids_and_counts() {
    let fx = fixture();
    let story = item(&fx, 10);
    assert_eq!(story.time, NOW - 5 * 3600);
    assert_eq!(story.descendants, 3);
    assert_eq!(story.kids, [13, 15]);
    let first = item(&fx, 13);
    assert_eq!((first.parent, first.kids.as_slice(), first.kind), (Some(10), &[14][..], ItemKind::Comment));
}

#[test]
fn replies_never_predate_their_parent() {
    let text = TEXT.replace(r#""ago": "3h", "text": "Thanks!""#, r#""ago": "9h", "text": "Thanks!""#);
    let fx = Fixture::parse(&text, Path::new("demo"), NOW).unwrap();
    assert_eq!(item(&fx, 14).time, item(&fx, 13).time + 60);
}

#[test]
fn users_are_filled_in() {
    let fx = fixture();
    let ann: User = serde_json::from_value(fx.get_json(&endpoints::user("ann")).unwrap()).unwrap();
    assert_eq!((ann.karma, ann.created), (4200, NOW - 3 * 365 * 86_400));
    assert_eq!(ann.submitted, [14, 10], "newest first");
    let cy: User = serde_json::from_value(fx.get_json(&endpoints::user("cy")).unwrap()).unwrap();
    assert!(cy.karma > 0 && cy.created < NOW);
    assert!(fx.get_json(&endpoints::user("nobody")).is_none());
}

#[test]
fn lists_follow_the_file() {
    let fx = fixture();
    let ids = |list| fx.get_json(&endpoints::list(list)).unwrap();
    assert_eq!(ids(StoryList::Top), json!([10, 11]));
    assert_eq!(ids(StoryList::New), json!([11, 10]));
    assert_eq!(ids(StoryList::Best), json!([11, 10]));
    assert_eq!(ids(StoryList::Ask), json!([11]));
    assert_eq!(ids(StoryList::Show), json!([10]));
    assert_eq!(ids(StoryList::Job), json!([12]));
    assert_eq!(fx.get_json(&endpoints::updated_items()).unwrap()[0], json!(15));
}

#[test]
fn search_matches_text_tags_and_urls() {
    let fx = fixture();
    let run = |q: SearchQuery| -> SearchResponse { serde_json::from_value(fx.get_json(&q.url()).unwrap()).unwrap() };
    let editors = run(SearchQuery::new("editor"));
    assert_eq!(editors.hits.iter().map(|h| h.object_id.as_str()).collect::<Vec<_>>(), ["11", "10"]);
    let comments = run(SearchQuery::new("large").tag(SearchTag::Comment));
    assert_eq!(comments.hits[0].story_title.as_deref(), Some("Show HN: A tiny editor"));
    let site = run(SearchQuery::new("tiny.dev").tag(SearchTag::Story).in_urls().sort(SearchSort::Date));
    assert_eq!(site.total, 1);
    assert_eq!(run(SearchQuery::new("editor").per_page(1).page(1)).hits[0].object_id, "10");
    // An author narrows any kind: ann's story and her reply, but not bob's.
    let ann = run(SearchQuery::new("").tag(SearchTag::Story).tag(SearchTag::Comment).author("ann"));
    assert_eq!(ann.total, 2);
    assert_eq!(run(SearchQuery::new("").tag(SearchTag::Comment).author("ann")).total, 1);
    // A time keeps what was posted since: the 2h story, not the 5h one.
    assert_eq!(run(SearchQuery::new("editor").since(NOW - 3 * 3600)).hits.iter().map(|h| h.object_id.as_str()).collect::<Vec<_>>(), ["11"]);
}

#[test]
fn previews_icons_and_other_urls() {
    let fx = fixture();
    let html = fx.page("https://tiny.dev/post").unwrap();
    assert!(html.contains(r#"property="og:image" content="https://tiny.dev/.demo/media/tiny.png""#));
    assert_eq!(fx.file("https://tiny.dev/.demo/media/tiny.png"), Some(Path::new("demo").join("media/tiny.png").as_path()));
    assert!(fx.file("https://tiny.dev/favicon.ico").is_some());
    assert_eq!(fx.get_json("https://example.com/latest").unwrap()["tag_name"], "v1.0.0");
    assert!(Fixture::passes_through("https://api.dicebear.com/9.x/thumbs/png?seed=ann"));
    assert!(!Fixture::passes_through("https://tiny.dev/post"));
}

#[test]
fn bad_times_are_reported() {
    let err = Fixture::parse(&TEXT.replace(r#""ago": "1d""#, r#""ago": "soon""#), Path::new("."), NOW).unwrap_err();
    assert!(err.to_string().contains("soon"));
}

#[test]
fn early_updates_hold_back_the_newest() {
    let fx = fixture();
    let url = |path: &str| format!("{FIREBASE_BASE}/{path}.json");
    let all = fx.get_json(&url("updates/items")).unwrap();
    let early = fx.get_json(&format!("{}{EARLY}", url("updates/items"))).unwrap();
    let (all, early) = (all.as_array().unwrap().len(), early.as_array().unwrap().len());
    assert_eq!(early, all.saturating_sub(HELD_BACK));
    assert!(fx.get_json(&format!("{}{EARLY}", url("topstories"))).is_none());
}

#[test]
fn finds_front_pages_and_keeps_the_archive_out_of_feeds() {
    let text = TEXT.replace(
        r#"{ "id": 11, "by": "bob""#,
        r#"{ "id": 9, "by": "cy", "ago": "1d", "title": "Older", "score": 150, "archive": true },
    { "id": 11, "by": "bob""#,
    );
    let fx = Fixture::parse(&text, Path::new("demo"), NOW).unwrap();
    let get = |url: String| fx.get_json(&url).unwrap();
    let top: Vec<ItemId> = serde_json::from_value(get(endpoints::list(StoryList::Top))).unwrap();
    assert!(!top.contains(&9));
    let day = |since: i64, until: i64| -> Vec<String> {
        let found: SearchResponse = serde_json::from_value(get(SearchQuery::new("").tag(SearchTag::FrontPage).since(since).until(until).url())).unwrap();
        found.hits.into_iter().map(|h| h.object_id).collect()
    };
    assert_eq!(day(NOW - 2 * 86_400, NOW - 3600), vec!["11".to_string(), "9".to_string()]);
    assert_eq!(day(NOW - 2 * 86_400, NOW - 80_000), vec!["9".to_string()]);
}

#[test]
fn polls_get_their_options() {
    let text = r#"{ "stories": [{ "id": 20, "type": "poll", "by": "ann", "ago": "1h", "title": "Poll: Tabs?", "options": [{ "text": "Yes", "score": 5 }, { "text": "No", "score": 2 }],
        "comments": [{ "by": "bob", "ago": "30m", "text": "Spaces" }] }] }"#;
    let fx = Fixture::parse(text, Path::new("demo"), NOW).unwrap();
    let poll = item(&fx, 20);
    assert_eq!((poll.parts.as_slice(), poll.kids.as_slice(), poll.descendants), (&[21, 22][..], &[23][..], 1));
    let no = item(&fx, 22);
    assert_eq!((no.kind, no.poll, no.score, no.text.as_deref()), (ItemKind::Pollopt, Some(20), 2, Some("No")));
    assert!(!fx.get_json(&format!("{FIREBASE_BASE}/topstories.json")).unwrap().as_array().unwrap().iter().any(|id| id == 21), "options are not stories");
}
