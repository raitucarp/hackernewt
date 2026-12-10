use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use hn_api::HnClient;
use hn_cache::{AppPaths, CacheStore, MediaCache, prune};
use tokio::runtime::Runtime;
use tokio::sync::watch;

use crate::sync::SyncMode;

const WORKER_THREADS: usize = 4;
const ITEM_RETENTION: Duration = Duration::from_secs(14 * 24 * 3600);
const MEDIA_RETENTION: Duration = Duration::from_secs(30 * 24 * 3600);
const READ_RETENTION_SECS: i64 = 90 * 24 * 3600;

#[derive(Debug, thiserror::Error)]
pub enum HubError {
    #[error("cannot create app folders: {0}")]
    Io(#[from] std::io::Error),
    #[error("cannot open cache: {0}")]
    Cache(#[from] hn_cache::CacheError),
}

/// Handle to the sync engine. Clone freely; all clones share one runtime.
#[derive(Clone)]
pub struct Hub {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) api: HnClient,
    pub(crate) store: CacheStore,
    pub(crate) media: MediaCache,
    pub(crate) paths: AppPaths,
    /// The current [`SyncMode`]; watchers follow changes.
    pub(crate) mode: Arc<watch::Sender<SyncMode>>,
}

impl Hub {
    /// Start the engine with the platform's default folders.
    pub fn start() -> Result<Self, HubError> {
        Self::start_at(AppPaths::resolve())
    }

    pub fn start_at(paths: AppPaths) -> Result<Self, HubError> {
        Self::start_with(paths, HnClient::new())
    }

    /// Start in demo mode: every answer comes from `fixture`, and nothing
    /// but avatars goes to the network.
    pub fn start_demo(paths: AppPaths, fixture: hn_api::fixture::Fixture) -> Result<Self, HubError> {
        Self::start_with(paths, HnClient::with_fixture(fixture))
    }

    fn start_with(paths: AppPaths, api: HnClient) -> Result<Self, HubError> {
        paths.ensure()?;
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(WORKER_THREADS).thread_name("hn-sync").enable_all().build()?;
        let hub = Self {
            rt: Arc::new(rt),
            api,
            store: CacheStore::open(&paths.database())?,
            media: MediaCache::new(paths.media()),
            paths,
            mode: Arc::new(watch::channel(SyncMode::default()).0),
        };
        hub.schedule_maintenance();
        hub.schedule_online_checks();
        Ok(hub)
    }

    /// Synchronous access to the cache (settings, saved jobs).
    pub fn store(&self) -> &CacheStore {
        &self.store
    }

    pub fn paths(&self) -> &AppPaths {
        &self.paths
    }

    /// Whether this hub serves demo data instead of Hacker News.
    pub fn is_demo(&self) -> bool {
        self.api.fixture().is_some()
    }

    /// Run `fut` on the sync runtime; the returned future can be awaited
    /// from any executor. `None` means the task panicked or was cancelled.
    pub fn spawn<T, F>(&self, fut: F) -> impl Future<Output = Option<T>> + Send + 'static + use<T, F>
    where
        T: Send + 'static,
        F: Future<Output = T> + Send + 'static,
    {
        let handle = self.rt.spawn(fut);
        async move { handle.await.ok() }
    }

    /// Run blocking work (disk IO, parsing) on the runtime's blocking pool.
    pub(crate) fn spawn_blocking<T, F>(&self, f: F) -> impl Future<Output = Option<T>> + Send + 'static + use<T, F>
    where
        T: Send + 'static,
        F: FnOnce() -> T + Send + 'static,
    {
        let handle = self.rt.spawn_blocking(f);
        async move { handle.await.ok() }
    }

    fn schedule_maintenance(&self) {
        let (store, media) = (self.store.clone(), self.media.clone());
        self.rt.spawn_blocking(move || {
            match prune::prune_items(&store, ITEM_RETENTION) {
                Ok(n) if n > 0 => log::info!("pruned {n} cached items"),
                Err(err) => log::warn!("item prune failed: {err}"),
                _ => {}
            }
            if let Err(err) = store.prune_history(ITEM_RETENTION.as_secs() as i64) {
                log::warn!("score history prune failed: {err}");
            }
            if let Err(err) = store.prune_front_page(ITEM_RETENTION.as_secs() as i64) {
                log::warn!("front-page history prune failed: {err}");
            }
            if let Err(err) = store.prune_reads(READ_RETENTION_SECS) {
                log::warn!("read history prune failed: {err}");
            }
            let n = prune::prune_media(&media, MEDIA_RETENTION);
            if n > 0 {
                log::info!("pruned {n} media files");
            }
        });
    }
}
