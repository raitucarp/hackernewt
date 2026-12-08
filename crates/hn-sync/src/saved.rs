//! Saved stories and comments, readable offline: the cache is told which
//! items are saved (so pruning and clearing keep their threads), and saving
//! one loads its whole thread into the cache.

use hn_api::ItemId;

use crate::hub::Hub;

/// A thread is loaded up to this many items; the rest load as it is read.
const THREAD_LIMIT: usize = 2_000;

impl Hub {
    /// Record `ids` as the saved items, replacing the earlier list.
    pub fn set_saved(&self, ids: Vec<ItemId>) {
        let store = self.store.clone();
        self.rt.spawn_blocking(move || {
            if let Err(err) = store.set_kept(&ids) {
                log::warn!("could not record saved items: {err}");
            }
        });
    }

    /// Load the thread under `root` into the cache, level by level, and
    /// say how many items arrived. Offline, it stops at the first level
    /// that cannot be fetched.
    pub fn load_thread(&self, root: ItemId) -> impl Future<Output = usize> + use<> {
        let (api, store) = (self.api.clone(), self.store.clone());
        let task = self.spawn(async move {
            let (mut level, mut loaded) = (vec![root], 0);
            while !level.is_empty() && loaded < THREAD_LIMIT {
                level.truncate(THREAD_LIMIT - loaded);
                let items = api.items(&level).await;
                if items.is_empty() {
                    break;
                }
                if let Err(err) = store.put_items(&items) {
                    log::warn!("cache write failed: {err}");
                    break;
                }
                loaded += items.len();
                level = items.into_iter().filter(|i| !i.deleted && !i.dead).flat_map(|i| i.kids).collect();
            }
            loaded
        });
        async move { task.await.unwrap_or(0) }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use futures::executor::block_on;
    use hn_api::fixture::Fixture;
    use hn_cache::AppPaths;

    use super::*;

    const STORY: ItemId = 47100002;
    const URL: &str = "https://fernhollow.dev/posts/build-cache";

    /// redb keeps the file locked until the last handle of the first hub
    /// is gone, which can take a moment after it is dropped.
    fn reopen(paths: &AppPaths, fixture: impl Fn() -> Fixture) -> Hub {
        for _ in 0..50 {
            if let Ok(hub) = Hub::start_demo(paths.clone(), fixture()) {
                return hub;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("the cache stayed locked");
    }

    #[test]
    fn a_saved_story_reads_offline_after_clearing_the_cache() {
        let root = std::env::temp_dir().join(format!("hn-saved-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let paths = AppPaths::under(&root);
        let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/demo/fixture.json");

        // Online: save the story, as the app does, and read another one.
        let online = reopen(&paths, || Fixture::load(&demo).unwrap());
        let loaded = block_on(online.load_thread(STORY));
        assert!(loaded > 1, "the story and its replies load");
        let article = block_on(online.article(URL.into())).unwrap();
        online.store().keep_article(STORY, URL, &article).unwrap();
        online.store().set_kept(&[STORY]).unwrap();
        assert_eq!(block_on(online.items(vec![47100003])).len(), 1);
        let thread: Vec<ItemId> = online.store().kept_tree().unwrap().into_iter().collect();
        assert_eq!(thread.len(), loaded);
        drop(online);

        // Offline (a demo with no data answers nothing), after Clear cache.
        let offline = reopen(&paths, Fixture::default);
        assert!(block_on(offline.clear_cache()));
        assert_eq!(block_on(offline.items(thread.clone())).len(), thread.len());
        assert_eq!(block_on(offline.article(URL.into())), Ok(article));
        assert!(block_on(offline.items(vec![47100003])).is_empty(), "unsaved stories go");
        drop(offline);
        let _ = std::fs::remove_dir_all(root);
    }
}
