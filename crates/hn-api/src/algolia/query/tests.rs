use super::*;

#[test]
fn builds_url() {
    let url = SearchQuery::new("rust gpui").tag(SearchTag::Story).tag(SearchTag::Comment).url();
    assert!(url.starts_with("https://hn.algolia.com/api/v1/search?query=rust+gpui"));
    assert!(url.contains("tags=%28story%2Ccomment%29"));
    assert!(!url.contains("restrictSearchableAttributes"));
}

#[test]
fn narrows_to_an_author() {
    let url = SearchQuery::new("rust").tag(SearchTag::Story).tag(SearchTag::Comment).author("pg").url();
    assert!(url.contains("tags=%28story%2Ccomment%29%2Cauthor_pg"));
    let url = SearchQuery::new("").author("pg").url();
    assert!(url.contains("tags=author_pg"));
}

#[test]
fn narrows_to_a_time() {
    let url = SearchQuery::new("rust").since(1_700_000_000).url();
    assert!(url.contains("numericFilters=created_at_i%3E%3D1700000000"));
    assert!(!SearchQuery::new("rust").url().contains("numericFilters"));
    let url = SearchQuery::new("").tag(SearchTag::FrontPage).since(10).until(20).url();
    assert!(url.contains("tags=%28front_page%29"));
    assert!(url.contains("numericFilters=created_at_i%3E%3D10%2Ccreated_at_i%3C20"));
}

#[test]
fn searches_urls_for_a_site() {
    let url = SearchQuery::new("example.com").sort(SearchSort::Date).tag(SearchTag::Story).in_urls().url();
    assert!(url.starts_with("https://hn.algolia.com/api/v1/search_by_date?query=example.com"));
    assert!(url.contains("restrictSearchableAttributes=url"));
    assert!(SearchQuery::new("rust").exact().url().contains("typoTolerance=false"));
    assert!(!url.contains("typoTolerance"));
}
