//! Link previews: OpenGraph / Twitter-card metadata of a web page.

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::client::HnClient;
use crate::error::Result;

/// The `<head>` matters most, and most articles fit too; stop downloading
/// after this many bytes.
const HEAD_LIMIT: usize = 384 * 1024;
/// Fewer words than this is a page, not an article worth timing.
const MIN_WORDS: usize = 200;

/// Metadata shown in a story's link-preview card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct LinkPreview {
    pub url: String,
    pub title: Option<String>,
    pub description: Option<String>,
    /// Absolute URL of the preview image.
    pub image: Option<String>,
    pub site_name: Option<String>,
    /// Absolute URL of the site icon (declared, or `/favicon.ico`).
    #[serde(default)]
    pub icon: Option<String>,
    /// Words in the page's article, when the whole page arrived and has one
    /// (see `article::parse`): for reading-time estimates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<usize>,
}

impl LinkPreview {
    pub fn is_empty(&self) -> bool {
        self.title.is_none() && self.description.is_none() && self.image.is_none()
    }

    /// What we can still show when the page refuses us: its site icon.
    pub fn fallback(url: &str) -> Self {
        Self { url: url.to_string(), icon: default_icon(url), ..Default::default() }
    }
}

/// `https://host/favicon.ico` for any page on `host`.
pub fn default_icon(page_url: &str) -> Option<String> {
    absolute(page_url, "/favicon.ico")
}

static META: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<meta\s[^>]*>").unwrap());
static ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)([a-z:_-]+)\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());
static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<link\s[^>]*>").unwrap());
static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap());

/// Download `url` and extract its preview metadata.
pub async fn fetch(client: &HnClient, url: &str) -> Result<LinkPreview> {
    let body = client.page(url, HEAD_LIMIT).await?;
    let html = String::from_utf8_lossy(&body);
    let mut preview = parse(url, &html);
    // A page cut off at the limit would undercount its article.
    if body.len() < HEAD_LIMIT {
        preview.words = crate::article::parse(url, &html).map(|a| a.words).filter(|w| *w >= MIN_WORDS);
    }
    Ok(preview)
}

/// Extract preview metadata from HTML.
pub fn parse(page_url: &str, html: &str) -> LinkPreview {
    let mut preview = LinkPreview { url: page_url.to_string(), ..Default::default() };
    let mut fallback_desc = None;
    let mut fallback_image = None;
    for tag in META.find_iter(html) {
        let (mut key, mut content) = (None, None);
        for cap in ATTR.captures_iter(tag.as_str()) {
            let value = cap.get(2).or(cap.get(3)).map(|m| m.as_str()).unwrap_or_default();
            match cap[1].to_ascii_lowercase().as_str() {
                "property" | "name" => key = Some(value.to_ascii_lowercase()),
                "content" => content = Some(clean(value)),
                _ => {}
            }
        }
        let (Some(key), Some(content)) = (key, content) else { continue };
        if content.is_empty() {
            continue;
        }
        match key.as_str() {
            "og:title" => preview.title = Some(content),
            "og:description" => preview.description = Some(content),
            "og:image" | "og:image:url" | "og:image:secure_url" => {
                preview.image.get_or_insert(content);
            }
            "og:site_name" => preview.site_name = Some(content),
            "twitter:image" | "twitter:image:src" => fallback_image = Some(content),
            "description" | "twitter:description" => fallback_desc = Some(content),
            _ => {}
        }
    }
    preview.icon = icon_link(html).and_then(|href| absolute(page_url, &href)).or_else(|| default_icon(page_url));
    if preview.title.is_none() {
        preview.title = TITLE.captures(html).map(|c| clean(&c[1])).filter(|t| !t.is_empty());
    }
    preview.description = preview.description.or(fallback_desc);
    preview.image = preview.image.or(fallback_image).and_then(|i| absolute(page_url, &i));
    preview
}

/// The best `<link rel="…icon…" href="…">`: prefer PNG/SVG over ICO.
fn icon_link(html: &str) -> Option<String> {
    let mut icons: Vec<String> = LINK
        .find_iter(html)
        .filter_map(|tag| {
            let (mut rel, mut href) = (String::new(), None);
            for cap in ATTR.captures_iter(tag.as_str()) {
                let value = cap.get(2).or(cap.get(3)).map(|m| m.as_str()).unwrap_or_default();
                match cap[1].to_ascii_lowercase().as_str() {
                    "rel" => rel = value.to_ascii_lowercase(),
                    "href" => href = Some(clean(value)),
                    _ => {}
                }
            }
            href.filter(|_| rel.split_whitespace().any(|r| r == "icon" || r == "apple-touch-icon"))
        })
        .collect();
    icons.sort_by_key(|href| href.to_ascii_lowercase().ends_with(".ico"));
    icons.into_iter().next()
}

fn clean(raw: &str) -> String {
    let decoded = html_escape::decode_html_entities(raw);
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn absolute(base: &str, href: &str) -> Option<String> {
    let base = url::Url::parse(base).ok()?;
    let joined = base.join(href).ok()?;
    matches!(joined.scheme(), "http" | "https").then(|| joined.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_og_tags() {
        let html = r#"<head><title>Fallback</title>
            <meta content="Hello &amp; welcome" property="og:title">
            <meta name='description' content='A page'>
            <meta property="og:image" content="/img/cover.png"></head>"#;
        let p = parse("https://example.com/post/1", html);
        assert_eq!(p.title.as_deref(), Some("Hello & welcome"));
        assert_eq!(p.description.as_deref(), Some("A page"));
        assert_eq!(p.image.as_deref(), Some("https://example.com/img/cover.png"));
        assert_eq!(p.icon.as_deref(), Some("https://example.com/favicon.ico"));
    }

    #[test]
    fn prefers_declared_png_icon() {
        let html = r#"<link rel="shortcut icon" href="/f.ico"><link rel="icon" type="image/png" href="/i/32.png">"#;
        let p = parse("https://example.com/a", html);
        assert_eq!(p.icon.as_deref(), Some("https://example.com/i/32.png"));
        assert_eq!(LinkPreview::fallback("https://x.org/y").icon.as_deref(), Some("https://x.org/favicon.ico"));
    }
}
