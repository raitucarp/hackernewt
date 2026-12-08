//! Reading mode: the readable text of a linked page. Scripts, menus,
//! headers, footers and asides are dropped; what is left of the page's
//! `<article>` (or `<main>`, or body) becomes headings, paragraphs, list
//! items, quotes and code. Pages with too little text, such as apps or
//! video pages, give `None`: they are better opened in a browser.

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::client::HnClient;
use crate::error::{ApiError, Result};
use crate::opengraph;

/// Pages are read up to this size.
const PAGE_LIMIT: usize = 3 * 1024 * 1024;
/// Fewer words than this is not an article.
const MIN_WORDS: usize = 60;
/// Blocks kept at most.
const MAX_BLOCKS: usize = 600;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Block {
    Heading(String),
    Para(String),
    Item(String),
    Quote(String),
    Code(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Article {
    pub url: String,
    pub title: Option<String>,
    pub site: Option<String>,
    pub blocks: Vec<Block>,
    pub words: usize,
}

impl Article {
    /// Minutes to read, at about 230 words a minute.
    pub fn minutes(&self) -> usize {
        self.words.div_ceil(230).max(1)
    }
}

static NOISE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<!--.*?-->|<(script|style|noscript|svg|nav|header|footer|aside|form|iframe|template|button|select|figure)\b[^>]*>.*?</(?:script|style|noscript|svg|nav|header|footer|aside|form|iframe|template|button|select|figure)\s*>").expect("valid regex")
});
static ARTICLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<article\b[^>]*>(.*)</article\s*>").expect("valid regex"));
static MAIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<main\b[^>]*>(.*)</main\s*>").expect("valid regex"));
static BODY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<body\b[^>]*>(.*)</body\s*>").expect("valid regex"));
static BLOCK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<(h[1-6]|p|li|blockquote|pre)\b[^>]*>(.*?)</(?:h[1-6]|p|li|blockquote|pre)\s*>").expect("valid regex"));
static BREAK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<br\s*/?>|</p\s*>").expect("valid regex"));
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]*>").expect("valid regex"));

/// Tags out, entities decoded, whitespace collapsed (kept as is in code).
fn text(html: &str, code: bool) -> String {
    let html = BREAK.replace_all(html, "\n");
    let plain = html_escape::decode_html_entities(&TAG.replace_all(&html, "")).into_owned();
    if code {
        return plain.trim_matches('\n').trim_end().to_string();
    }
    plain.split('\n').map(|line| line.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

/// The readable part of `html`, if there is enough of it.
pub fn parse(url: &str, html: &str) -> Option<Article> {
    let cleaned = NOISE.replace_all(html, "");
    let scope = [&*ARTICLE, &*MAIN, &*BODY].iter().find_map(|re| re.captures(&cleaned).map(|c| c[1].to_string())).unwrap_or_else(|| cleaned.to_string());
    let mut blocks = Vec::new();
    for cap in BLOCK.captures_iter(&scope).take(MAX_BLOCKS) {
        let tag = cap[1].to_ascii_lowercase();
        let body = text(&cap[2], tag == "pre");
        if body.is_empty() {
            continue;
        }
        blocks.push(match tag.as_str() {
            "pre" => Block::Code(body),
            "li" => Block::Item(body),
            "blockquote" => Block::Quote(body),
            "p" => Block::Para(body),
            _ => Block::Heading(body),
        });
    }
    let words = blocks
        .iter()
        .map(|b| match b {
            Block::Para(t) | Block::Item(t) | Block::Quote(t) => t.split_whitespace().count(),
            _ => 0,
        })
        .sum();
    if words < MIN_WORDS {
        return None;
    }
    let meta = opengraph::parse(url, html);
    // The page's own headline repeats the title shown above it.
    let same = |t: &str| meta.title.as_deref().is_some_and(|title| title.trim().eq_ignore_ascii_case(t.trim()));
    if let Some(Block::Heading(first)) = blocks.first()
        && same(first)
    {
        blocks.remove(0);
    }
    Some(Article { url: url.to_string(), title: meta.title, site: meta.site_name, blocks, words })
}

/// Fetch `url` and read it.
pub async fn fetch(client: &HnClient, url: &str) -> Result<Article> {
    let body = client.page(url, PAGE_LIMIT).await?;
    let html = String::from_utf8_lossy(&body);
    parse(url, &html).ok_or_else(|| ApiError::NotFound(format!("no readable text at {url}")))
}

#[cfg(test)]
mod tests {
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
}
