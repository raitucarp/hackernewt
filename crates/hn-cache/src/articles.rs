//! Articles of saved stories: the readable text reading mode found, kept
//! with the story so it opens offline. Other articles are not kept.

use hn_api::ItemId;
use hn_api::article::Article;
use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::store::CacheStore;
use crate::tables::ARTICLES;

#[derive(Serialize, Deserialize)]
pub(crate) struct Kept {
    /// The saved story the article belongs to.
    pub(crate) story: ItemId,
    pub(crate) article: Article,
}

impl CacheStore {
    /// The kept article for the page at `url`, if its story was saved.
    pub fn kept_article(&self, url: &str) -> Option<Article> {
        let read = || -> Result<Option<Article>> {
            let tx = self.db().begin_read()?;
            let table = tx.open_table(ARTICLES)?;
            let Some(value) = table.get(url)? else { return Ok(None) };
            Ok(serde_json::from_slice::<Kept>(value.value()).ok().map(|k| k.article))
        };
        read().unwrap_or_else(|err| {
            log::warn!("kept article unavailable: {err}");
            None
        })
    }

    /// Keep the article at `url` for the saved story `story`.
    pub fn keep_article(&self, story: ItemId, url: &str, article: &Article) -> Result<()> {
        let bytes = serde_json::to_vec(&Kept { story, article: article.clone() })?;
        let tx = self.db().begin_write()?;
        tx.open_table(ARTICLES)?.insert(url, bytes.as_slice())?;
        tx.commit()?;
        Ok(())
    }

    /// Drop the articles of stories that are no longer saved; returns how
    /// many went.
    pub fn drop_articles(&self, saved: impl Fn(ItemId) -> bool) -> Result<usize> {
        let stale: Vec<String> = {
            let tx = self.db().begin_read()?;
            let table = tx.open_table(ARTICLES)?;
            let mut stale = Vec::new();
            for row in table.iter()? {
                let (k, v) = row?;
                if serde_json::from_slice::<Kept>(v.value()).map_or(true, |kept| !saved(kept.story)) {
                    stale.push(k.value().to_string());
                }
            }
            stale
        };
        let tx = self.db().begin_write()?;
        {
            let mut table = tx.open_table(ARTICLES)?;
            for url in &stale {
                table.remove(url.as_str())?;
            }
        }
        tx.commit()?;
        Ok(stale.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_articles_round_trip_and_go_with_their_story() {
        let dir = std::env::temp_dir().join(format!("hn-articles-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = CacheStore::open(&dir.join("t.redb")).unwrap();
        let article = Article { url: "https://a.dev/1".into(), title: Some("A".into()), site: None, blocks: Vec::new(), words: 120 };
        store.keep_article(7, "https://a.dev/1", &article).unwrap();
        store.keep_article(8, "https://a.dev/2", &article).unwrap();
        assert_eq!(store.kept_article("https://a.dev/1"), Some(article));
        assert_eq!(store.kept_article("https://a.dev/3"), None);
        assert_eq!(store.drop_articles(|id| id == 8).unwrap(), 1);
        assert!(store.kept_article("https://a.dev/1").is_none());
        assert!(store.kept_article("https://a.dev/2").is_some());
        let _ = std::fs::remove_dir_all(dir);
    }
}
