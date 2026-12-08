//! Reading mode against pages shaped like real ones.

use super::*;

fn words(n: usize) -> String {
    vec!["word"; n].join(" ")
}

#[test]
fn keeps_the_article_and_drops_the_rest() {
    let html = format!(
        r#"<html><head><title>Cache notes</title></head><body><nav><p>Home About</p></nav>
        <article><h1>Cache notes</h1><h2>Why it was slow</h2><p>{} &amp; more</p><ul><li>One <b>thing</b></li></ul>
        <blockquote><p>Quoted.</p></blockquote><pre><code>let x = 1;
  x + 1</code></pre><script>alert(1)</script></article><footer><p>© 2026</p></footer></body></html>"#,
        words(70)
    );
    let article = parse("https://a.dev/post", &html).unwrap();
    assert_eq!(article.title.as_deref(), Some("Cache notes"));
    assert_eq!(article.blocks[0], Block::Heading("Why it was slow".into()));
    assert!(matches!(&article.blocks[1], Block::Para(t) if t.ends_with("word & more")));
    assert_eq!(article.blocks[2], Block::Item("One thing".into()));
    assert_eq!(article.blocks[3], Block::Quote("Quoted.".into()));
    assert_eq!(article.blocks[4], Block::Code("let x = 1;\n  x + 1".into()));
    assert_eq!(article.blocks.len(), 5);
    assert_eq!(article.minutes(), 1);
}

#[test]
fn too_little_text_is_not_an_article() {
    assert!(parse("https://a.dev", "<body><p>Sign in to continue.</p></body>").is_none());
}

fn para(n: usize) -> String {
    format!("<p>{}, and so on.</p>", words(n))
}

fn texts(article: &Article) -> Vec<String> {
    article
        .blocks
        .iter()
        .map(|b| match b {
            Block::Heading(t) | Block::Para(t) | Block::Item(t) | Block::Quote(t) | Block::Code(t) => t.clone(),
        })
        .collect()
}

#[test]
fn an_open_list_item_does_not_swallow_the_page() {
    // A mailing-list archive: a menu of unclosed <li>s, then the mail.
    let html = format!("<body><ul class=menu><li><a href=/>Products</a><li><a href=/s>Services</a></ul><pre>From: someone\n\n{}</pre></body>", words(80));
    let article = parse("https://a.dev/list", &html).unwrap();
    assert!(matches!(&article.blocks[0], Block::Code(t) if t.starts_with("From: someone\n\nword")));
    assert!(!texts(&article).iter().any(|t| t.contains("Products")));
}

#[test]
fn comments_related_stories_and_menus_are_dropped() {
    let html = format!(
        r##"<body><div class="site-header"><a href="/">Home</a> <a href="/about">About</a></div>
        <article class="newspost"><h2>Section</h2>{}{}
        <article class="forumpost"><p>A comment that goes on, and on, and on for a while.</p></article></article>
        <div id="comments"><p>Another comment, long enough to count as a paragraph here.</p></div>
        <ul class="toc"><li><a href="#a">Part one</a></li><li><a href="#b">Part two</a></li></ul></body>"##,
        para(40),
        para(41)
    );
    let all = texts(&parse("https://a.dev/news", &html).unwrap()).join("\n");
    assert!(all.starts_with("Section\nword"));
    for gone in ["Home", "comment", "Part one"] {
        assert!(!all.contains(gone), "{gone} should be dropped");
    }
}

#[test]
fn an_article_split_across_containers_is_read_whole() {
    let chunk = |n: usize| format!(r#"<div class="grid"><div class="body"><div class="inner">{}{}</div></div></div>"#, para(30 + n), para(30));
    let html = format!("<body><main>{}<div class=ad>Advertisement</div>{}{}</main></body>", chunk(1), chunk(2), chunk(3));
    let article = parse("https://a.dev/long", &html).unwrap();
    assert_eq!(article.blocks.len(), 6);
}

#[test]
fn wrapping_is_spaces_and_br_breaks_a_line() {
    let html = format!("<body><article><p>One line\n  wrapped in the source<br>and a second line.</p>{}</article></body>", para(70));
    let article = parse("https://a.dev/wrap", &html).unwrap();
    assert_eq!(article.blocks[0], Block::Para("One line wrapped in the source\nand a second line.".into()));
}

#[test]
fn hidden_text_and_closed_drawers_are_left_out() {
    let html = format!(
        r#"<body><div class="finding-header"><h2>Finding</h2>{}</div><span class="sr-only">Skip to content</span>
        <p hidden>Secret.</p><details><summary>Notes</summary>{}</details><p>By</p></body>"#,
        para(70),
        para(90)
    );
    let all = texts(&parse("https://a.dev/f", &html).unwrap());
    assert_eq!(all.len(), 2, "{all:?}");
    assert_eq!(all[0], "Finding");
}
