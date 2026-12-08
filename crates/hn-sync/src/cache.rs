//! Cache size and housekeeping, for the settings page.

use hn_cache::clear::dir_size;

use crate::hub::Hub;

#[derive(Debug, Clone, Copy, Default)]
pub struct CacheUsage {
    pub database: u64,
    pub media: u64,
}

impl Hub {
    pub fn cache_usage(&self) -> impl Future<Output = CacheUsage> + use<> {
        let (db, media) = (self.paths.database(), self.media.root().clone());
        let task = self.spawn_blocking(move || CacheUsage { database: std::fs::metadata(&db).map(|m| m.len()).unwrap_or(0), media: dir_size(&media) });
        async move { task.await.unwrap_or_default() }
    }

    /// Drop fetched items, users, lists, previews and media. Settings,
    /// saved jobs, reading history and the threads of saved posts stay.
    pub fn clear_cache(&self) -> impl Future<Output = bool> + use<> {
        let (store, media) = (self.store.clone(), self.media.clone());
        let task = self.spawn_blocking(move || {
            let db = store.clear_fetched().map_err(|e| log::warn!("clearing cached data failed: {e}")).is_ok();
            let files = media.clear().map_err(|e| log::warn!("clearing media failed: {e}")).is_ok();
            db && files
        });
        async move { task.await.unwrap_or(false) }
    }
}
