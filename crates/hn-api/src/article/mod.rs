//! Reading mode: the readable text of a linked page. The page becomes a
//! forgiving tree ([`dom`]), the part that holds the article is found by
//! scoring its paragraphs ([`score`]), and that part becomes headings,
//! paragraphs, list items, quotes and code ([`blocks`]). Pages with too
//! little text, such as apps or video pages, give `None`: they are better
//! opened in a browser.

mod blocks;
mod dom;
mod facts;
mod score;
mod tags;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use crate::client::HnClient;
use crate::error::{ApiError, Result};
use crate::opengraph;

/// Pages are read up to this size.
const PAGE_LIMIT: usize = 3 * 1024 * 1024;
/// Fewer words than this is not an article.
const MIN_WORDS: usize = 60;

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

/// The readable part of `html`, if there is enough of it.
pub fn parse(url: &str, html: &str) -> Option<Article> {
    let tree = dom::parse(html);
    let facts = facts::facts(&tree);
    let mut blocks = blocks::blocks(&tree, &facts, &score::article(&tree, &facts));
    let words = blocks
        .iter()
        .map(|b| match b {
            Block::Heading(_) => 0,
            Block::Para(t) | Block::Item(t) | Block::Quote(t) | Block::Code(t) => t.split_whitespace().count(),
        })
        .sum();
    if words < MIN_WORDS {
        return None;
    }
    let meta = opengraph::parse(url, html);
    // The page's own headline repeats the title shown above it.
    let title = meta.title.as_deref().map(|t| t.trim().to_lowercase()).unwrap_or_default();
    let repeats = |b: &Block| matches!(b, Block::Heading(t) | Block::Para(t) if !title.is_empty() && title.starts_with(&t.trim().to_lowercase()) && t.len() * 2 > title.len());
    while blocks.first().is_some_and(repeats) {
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
