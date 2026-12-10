//! Search inside the articles kept on this computer: those of saved stories
//! and of the morning download. Every word must appear in the article's
//! title or text, case ignored; each hit brings a snippet around the first
//! word found, so you can see why it matched.

use hn_api::ItemId;
use hn_api::article::Block;
use redb::{ReadableDatabase, ReadableTable};

use crate::articles::Kept;
use crate::error::Result;
use crate::store::CacheStore;
use crate::tables::ARTICLES;

/// A kept article that holds every word searched for.
#[derive(Debug, Clone, PartialEq)]
pub struct ArticleHit {
    /// The story the article belongs to.
    pub story: ItemId,
    pub url: String,
    pub title: String,
    pub site: String,
    /// About 180 characters around the first word found.
    pub snippet: String,
}

impl CacheStore {
    /// Kept articles holding every one of `words` (lowercase), up to
    /// `limit`, longest first. An unreadable cache finds nothing.
    pub fn search_articles(&self, words: &[String], limit: usize) -> Vec<ArticleHit> {
        if words.is_empty() {
            return Vec::new();
        }
        let mut found = self.matching(words).unwrap_or_else(|err| {
            log::warn!("article search failed: {err}");
            Vec::new()
        });
        found.sort_by_key(|(words, _)| std::cmp::Reverse(*words));
        found.into_iter().take(limit).map(|(_, hit)| hit).collect()
    }

    fn matching(&self, words: &[String]) -> Result<Vec<(usize, ArticleHit)>> {
        let tx = self.db().begin_read()?;
        let table = tx.open_table(ARTICLES)?;
        let mut out = Vec::new();
        for row in table.iter()? {
            let (url, value) = row?;
            let Ok(kept) = serde_json::from_slice::<Kept>(value.value()) else { continue };
            let text = kept.article.blocks.iter().map(text_of).collect::<Vec<_>>().join(" ");
            let title = kept.article.title.clone().unwrap_or_default();
            let hay = format!("{title} {text}").to_lowercase();
            if !words.iter().all(|w| hay.contains(w.as_str())) {
                continue;
            }
            let site = kept.article.site.clone().unwrap_or_default();
            let hit = ArticleHit { story: kept.story, url: url.value().to_string(), title, site, snippet: snippet(&text, words) };
            out.push((kept.article.words, hit));
        }
        Ok(out)
    }
}

fn text_of(block: &Block) -> &str {
    match block {
        Block::Heading(t) | Block::Para(t) | Block::Item(t) | Block::Quote(t) | Block::Code(t) => t,
    }
}

/// Where `word` first appears in `text`, case ignored, as a byte offset.
fn find(text: &str, word: &str) -> Option<usize> {
    let mut lower = String::with_capacity(text.len());
    let mut starts = Vec::with_capacity(text.len());
    for (at, ch) in text.char_indices() {
        for low in ch.to_lowercase() {
            starts.extend(std::iter::repeat_n(at, low.len_utf8()));
            lower.push(low);
        }
    }
    lower.find(word).map(|ix| starts[ix])
}

/// About 180 characters of `text` around the first of `words` found in it,
/// cut at spaces, with "…" where it was cut.
pub fn snippet(text: &str, words: &[String]) -> String {
    let at = words.iter().filter_map(|w| find(text, w)).min().unwrap_or(0);
    let before: Vec<(usize, char)> = text[..at].char_indices().collect();
    let mut start = before.len().checked_sub(60).map_or(0, |ix| before[ix].0);
    if start > 0 {
        start = text[start..at].find(' ').map_or(start, |sp| start + sp + 1);
    }
    let mut end = text[start..].char_indices().nth(180).map_or(text.len(), |(ix, _)| start + ix);
    if end < text.len() {
        end = text[start..end].rfind(' ').map_or(end, |sp| start + sp);
    }
    let lead = if start > 0 { "…" } else { "" };
    let tail = if end < text.len() { "…" } else { "" };
    format!("{lead}{}{tail}", text[start..end].trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use hn_api::article::Article;

    #[test]
    fn finds_kept_articles_by_every_word() {
        let dir = tempfile::tempdir().unwrap();
        let store = CacheStore::open(&dir.path().join("t.redb")).unwrap();
        let blocks = vec![Block::Heading("Sync".into()), Block::Para("Plain files travel well. CRDTs merge the rest without a server.".into())];
        let article = Article { url: "https://a.example".into(), title: Some("Local-first notes".into()), site: Some("a.example".into()), blocks, words: 12 };
        store.keep_article(7, "https://a.example", &article).unwrap();
        let hits = store.search_articles(&["crdts".into(), "local-first".into()], 5);
        assert_eq!(hits.len(), 1);
        assert_eq!((hits[0].story, hits[0].title.as_str()), (7, "Local-first notes"));
        assert!(hits[0].snippet.contains("CRDTs merge"), "{}", hits[0].snippet);
        assert!(store.search_articles(&["crdts".into(), "rust".into()], 5).is_empty());
        assert!(store.search_articles(&[], 5).is_empty());
    }

    #[test]
    fn snippets_cut_at_spaces_around_the_word() {
        let text = format!("{} needle {}", "hay ".repeat(40), "straw ".repeat(60));
        let cut = snippet(&text, &["needle".into()]);
        assert!(cut.starts_with('…') && cut.ends_with('…') && cut.contains("needle"), "{cut}");
        assert!(cut.chars().count() < 200, "{cut}");
        assert_eq!(snippet("Short text with Ünïcode", &["ünï".into()]), "Short text with Ünïcode");
    }
}
