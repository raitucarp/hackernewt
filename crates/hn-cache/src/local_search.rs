//! Search over every post in the cache, for when Hacker News search can't
//! be reached: the same query, answered the way the demo's fixture is (see
//! [`hn_api::algolia::local`]).

use std::cmp::Reverse;
use std::collections::HashMap;
use std::time::Instant;

use hn_api::algolia::{SearchQuery, SearchResponse, local};
use hn_api::{Item, ItemId};
use redb::{ReadableDatabase, ReadableTable};

use crate::entry::Stamped;
use crate::error::Result;
use crate::store::CacheStore;
use crate::tables::ITEMS;

impl CacheStore {
    /// Answer `query` from the posts on this computer, newest first among
    /// equals. A cache that can't be read answers with nothing.
    pub fn search_local(&self, query: &SearchQuery) -> SearchResponse {
        let started = Instant::now();
        let mut items = self.every_item().unwrap_or_else(|err| {
            log::warn!("cache search failed: {err}");
            Vec::new()
        });
        items.sort_by_key(|item| Reverse(item.time));
        let by_id: HashMap<ItemId, Item> = items.iter().map(|item| (item.id, item.clone())).collect();
        let mut response = local::answer(&query.url(), &items, &by_id);
        response.processing_ms = started.elapsed().as_millis() as u64;
        response
    }

    fn every_item(&self) -> Result<Vec<Item>> {
        let tx = self.db().begin_read()?;
        let table = tx.open_table(ITEMS)?;
        let mut items = Vec::new();
        for row in table.iter()? {
            let (_, value) = row?;
            if let Ok(stamped) = serde_json::from_slice::<Stamped<Item>>(value.value()) {
                items.push(stamped.value);
            }
        }
        Ok(items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hn_api::ItemKind;

    #[test]
    fn finds_cached_posts_and_their_stories() {
        let dir = tempfile::tempdir().unwrap();
        let store = CacheStore::open(&dir.path().join("t.redb")).unwrap();
        let story = Item { id: 1, kind: ItemKind::Story, by: Some("pg".into()), time: 10, title: Some("Lisp in a weekend".into()), kids: vec![2], ..Default::default() };
        let reply = Item { id: 2, kind: ItemKind::Comment, by: Some("rtm".into()), time: 20, parent: Some(1), text: Some("Lisp macros, again".into()), ..Default::default() };
        let other = Item { id: 3, kind: ItemKind::Story, by: Some("pg".into()), time: 30, title: Some("Startup ideas".into()), ..Default::default() };
        store.put_items(&[story, reply, other]).unwrap();

        let found = store.search_local(&SearchQuery::new("lisp"));
        assert_eq!(found.total, 2);
        let comment = found.hits.iter().find(|hit| hit.is_comment()).unwrap();
        assert_eq!((comment.story_id, comment.display_title()), (Some(1), "Lisp in a weekend"));

        assert_eq!(store.search_local(&SearchQuery::new("").author("pg")).total, 2);
        assert_eq!(store.search_local(&SearchQuery::new("lisp").since(15)).total, 1);
        assert_eq!(store.search_local(&SearchQuery::new("rust")).total, 0);
    }
}
