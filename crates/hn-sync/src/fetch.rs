//! Cache-first and network fetches for items, lists, users and search.

use std::collections::HashMap;
use std::future::Future;
use std::time::Duration;

use hn_api::algolia::{self, SearchQuery, SearchResponse};
use hn_api::{Item, ItemId, StoryList, User};
use hn_cache::Sample;

use crate::hub::Hub;

/// Users change slowly; refetch at most this often.
const USER_TTL: Duration = Duration::from_secs(10 * 60);

impl Hub {
    /// Cached ids of a list (may be empty on first launch).
    pub fn cached_list(&self, list: StoryList) -> impl Future<Output = Vec<ItemId>> + use<> {
        let store = self.store.clone();
        let task = self.spawn_blocking(move || store.list(list).map(|s| s.value).unwrap_or_default());
        async move { task.await.unwrap_or_default() }
    }

    /// Fresh ids of a list from the network, written through to the cache.
    pub fn list(&self, list: StoryList) -> impl Future<Output = Vec<ItemId>> + use<> {
        let (api, store) = (self.api.clone(), self.store.clone());
        let task = self.spawn(async move {
            match api.list(list).await {
                Ok(ids) => {
                    let _ = store.put_list(list, &ids);
                    if list == StoryList::Top
                        && let Err(err) = store.record_front_page(&ids)
                    {
                        log::warn!("front-page history: {err}");
                    }
                    ids
                }
                Err(err) => {
                    log::warn!("list {list:?}: {err}");
                    store.list(list).map(|s| s.value).unwrap_or_default()
                }
            }
        });
        async move { task.await.unwrap_or_default() }
    }

    /// Items already in the cache, in the order of `ids`.
    pub fn cached_items(&self, ids: Vec<ItemId>) -> impl Future<Output = Vec<Item>> + use<> {
        let store = self.store.clone();
        let task = self.spawn_blocking(move || store.items(&ids));
        async move { task.await.unwrap_or_default() }
    }

    /// Fresh items from the network (falling back to cache per item).
    pub fn items(&self, ids: Vec<ItemId>) -> impl Future<Output = Vec<Item>> + use<> {
        let (api, store) = (self.api.clone(), self.store.clone());
        let task = self.spawn(async move {
            let fresh = api.items(&ids).await;
            if let Err(err) = store.put_items(&fresh) {
                log::warn!("cache write failed: {err}");
            }
            if let Err(err) = store.record_history(&fresh) {
                log::warn!("score history write failed: {err}");
            }
            if fresh.len() == ids.len() {
                return fresh;
            }
            // Fill the gaps (offline, rate-limited) from the cache.
            ids.iter().filter_map(|id| fresh.iter().find(|i| i.id == *id).cloned().or_else(|| store.item(*id).map(|s| s.value))).collect()
        });
        async move { task.await.unwrap_or_default() }
    }

    /// Score history of the stories among `ids` (see [`hn_cache::history`]).
    pub fn histories(&self, ids: Vec<ItemId>) -> impl Future<Output = HashMap<ItemId, Vec<Sample>>> + use<> {
        let store = self.store.clone();
        let task = self.spawn_blocking(move || store.histories(&ids));
        async move { task.await.unwrap_or_default() }
    }

    /// Comments in the cached threads of `stories` holding all of `words`
    /// (see [`hn_cache::thread_search`]).
    pub fn search_threads(&self, stories: Vec<ItemId>, words: Vec<String>) -> impl Future<Output = HashMap<ItemId, Vec<hn_cache::thread_search::Hit>>> + use<> {
        let store = self.store.clone();
        let task = self.spawn_blocking(move || store.search_threads(&stories, &words));
        async move { task.await.unwrap_or_default() }
    }

    /// Stories whose score moved at or after `since`, newest change first.
    pub fn active_since(&self, since: i64, limit: usize) -> impl Future<Output = Vec<ItemId>> + use<> {
        let store = self.store.clone();
        let task = self.spawn_blocking(move || store.active_since(since, limit));
        async move { task.await.unwrap_or_default() }
    }

    /// The first `limit` visible direct replies of `parent`.
    pub fn replies(&self, parent: &Item, limit: usize) -> impl Future<Output = Vec<Item>> + use<> {
        // Over-fetch a little: some kids are deleted or dead.
        let ids: Vec<ItemId> = parent.kids.iter().take(limit + 3).copied().collect();
        let fetch = self.items(ids);
        async move {
            let mut kids: Vec<Item> = fetch.await.into_iter().filter(Item::is_visible).collect();
            kids.truncate(limit);
            kids
        }
    }

    /// A user, from cache when fresh, otherwise from the network.
    pub fn user(&self, name: String) -> impl Future<Output = Option<User>> + use<> {
        let (api, store) = (self.api.clone(), self.store.clone());
        let task = self.spawn(async move {
            let cached = store.user(&name);
            if let Some(hit) = cached.as_ref().filter(|s| s.is_fresh(USER_TTL)) {
                return Some(hit.value.clone());
            }
            match api.user(&name).await {
                Ok(user) => {
                    let _ = store.put_user(&user);
                    Some(user)
                }
                Err(err) => {
                    log::debug!("user {name}: {err}");
                    cached.map(|s| s.value)
                }
            }
        });
        async move { task.await.flatten() }
    }

    /// Full-text search through Algolia.
    pub fn search(&self, query: SearchQuery) -> impl Future<Output = Option<SearchResponse>> + use<> {
        let api = self.api.clone();
        let task = self.spawn(async move { algolia::search(&api, &query).await.inspect_err(|err| log::warn!("search failed: {err}")).ok() });
        async move { task.await.flatten() }
    }

    /// The same search over the posts in the cache, for offline use.
    pub fn search_local(&self, query: SearchQuery) -> impl Future<Output = Option<SearchResponse>> + use<> {
        let store = self.store.clone();
        self.spawn_blocking(move || store.search_local(&query))
    }

    /// Kept articles holding every one of `words` (lowercase).
    pub fn search_articles(&self, words: Vec<String>, limit: usize) -> impl Future<Output = Vec<hn_cache::ArticleHit>> + use<> {
        let store = self.store.clone();
        let task = self.spawn_blocking(move || store.search_articles(&words, limit));
        async move { task.await.unwrap_or_default() }
    }

    /// When `story` was on the front page, if it ever was.
    pub fn front_page(&self, story: ItemId) -> impl Future<Output = Option<hn_cache::FrontPage>> + use<> {
        let store = self.store.clone();
        let task = self.spawn_blocking(move || store.front_page(story));
        async move { task.await.flatten() }
    }
}
