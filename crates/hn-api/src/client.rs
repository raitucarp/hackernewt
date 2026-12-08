use std::sync::Arc;
use std::time::Duration;

use futures::{StreamExt, stream};
use serde::de::DeserializeOwned;

use crate::endpoints;
use crate::error::{ApiError, Result};
use crate::fixture::Fixture;
use crate::model::{Item, ItemId, StoryList, Updates, User};
use crate::reach::Reach;

/// How many item requests run at once when fetching a batch.
const BATCH_CONCURRENCY: usize = 24;
const USER_AGENT: &str = concat!("HackerNewt/", env!("CARGO_PKG_VERSION"));
const PAGE_AGENT: &str = concat!("Mozilla/5.0 (compatible; HackerNewt/", env!("CARGO_PKG_VERSION"), "; link preview)");

/// Async REST client for the Hacker News Firebase API.
///
/// Cheap to clone: the connection pool is shared.
#[derive(Clone)]
pub struct HnClient {
    http: reqwest::Client,
    /// Demo data answered in place of the network, when set.
    fixture: Option<Arc<Fixture>>,
    /// Whether Hacker News answered lately.
    reach: Reach,
}

impl Default for HnClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HnClient {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(Duration::from_secs(10))
            .pool_idle_timeout(Duration::from_secs(90))
            .build()
            .expect("TLS backend available");
        Self { http, fixture: None, reach: Reach::default() }
    }

    /// A client that answers from `fixture` instead of the network.
    pub fn with_fixture(fixture: Fixture) -> Self {
        Self { fixture: Some(Arc::new(fixture)), ..Self::new() }
    }

    /// The demo data this client answers from, if any.
    pub fn fixture(&self) -> Option<&Fixture> {
        self.fixture.as_deref()
    }

    /// Online or offline, as the last API request found.
    pub fn reach(&self) -> &Reach {
        &self.reach
    }

    /// The underlying HTTP client, shared with streams and downloads.
    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    /// GET `url` and decode JSON. `null` bodies map to `None`.
    pub async fn get_json<T: DeserializeOwned>(&self, url: &str) -> Result<Option<T>> {
        if let Some(fixture) = &self.fixture {
            return Ok(fixture.get_json(url).map(serde_json::from_value).transpose()?);
        }
        let sent = self.http.get(url).timeout(Duration::from_secs(20)).send().await;
        self.reach.note(&sent);
        let response = sent?.error_for_status()?;
        let bytes = response.bytes().await?;
        Ok(serde_json::from_slice::<Option<T>>(&bytes)?)
    }

    pub async fn item(&self, id: ItemId) -> Result<Item> {
        self.get_json(&endpoints::item(id)).await?.ok_or_else(|| ApiError::NotFound(format!("item {id}")))
    }

    pub async fn user(&self, name: &str) -> Result<User> {
        self.get_json(&endpoints::user(name)).await?.ok_or_else(|| ApiError::NotFound(format!("user {name}")))
    }

    /// Ids of a story collection (up to 500, 200 for Ask/Show/Job).
    pub async fn list(&self, list: StoryList) -> Result<Vec<ItemId>> {
        Ok(self.get_json(&endpoints::list(list)).await?.unwrap_or_default())
    }

    pub async fn max_item(&self) -> Result<ItemId> {
        Ok(self.get_json(&endpoints::max_item()).await?.unwrap_or_default())
    }

    pub async fn updates(&self) -> Result<Updates> {
        Ok(self.get_json(&endpoints::updates()).await?.unwrap_or_default())
    }

    /// Fetch many items concurrently, keeping the order of `ids`.
    /// Items that fail or no longer exist are skipped.
    pub async fn items(&self, ids: &[ItemId]) -> Vec<Item> {
        let mut found: Vec<(usize, Item)> = stream::iter(ids.iter().copied().enumerate())
            .map(|(ix, id)| async move { (ix, self.item(id).await) })
            .buffer_unordered(BATCH_CONCURRENCY)
            .filter_map(|(ix, res)| async move {
                match res {
                    Ok(item) => Some((ix, item)),
                    Err(err) => {
                        log::debug!("item fetch failed: {err}");
                        None
                    }
                }
            })
            .collect()
            .await;
        found.sort_by_key(|(ix, _)| *ix);
        found.into_iter().map(|(_, item)| item).collect()
    }

    /// Download at most `limit` bytes from `url`.
    pub async fn bytes(&self, url: &str, limit: usize) -> Result<Vec<u8>> {
        if let Some(fixture) = self.fixture.as_ref().filter(|_| !Fixture::passes_through(url)) {
            let path = fixture.file(url).ok_or_else(|| ApiError::NotFound(format!("demo file for {url}")))?.to_path_buf();
            // Small local files, demo only: reading them inline is fine.
            let mut bytes = std::fs::read(path).map_err(|err| ApiError::NotFound(format!("{url}: {err}")))?;
            bytes.truncate(limit);
            return Ok(bytes);
        }
        read_limited(self.http.get(url), limit).await
    }

    /// A web page as a browser would ask for it (HTML first, a language,
    /// a Mozilla-compatible agent that still names HackerNewt). Many sites
    /// refuse requests that look like bare API clients.
    pub async fn page(&self, url: &str, limit: usize) -> Result<Vec<u8>> {
        if let Some(fixture) = &self.fixture {
            return fixture.page(url).map(|html| html.as_bytes().iter().take(limit).copied().collect()).ok_or_else(|| ApiError::NotFound(format!("demo page {url}")));
        }
        let request = self
            .http
            .get(url)
            .header(reqwest::header::USER_AGENT, PAGE_AGENT)
            .header(reqwest::header::ACCEPT, "text/html,application/xhtml+xml;q=0.9,*/*;q=0.8")
            .header(reqwest::header::ACCEPT_LANGUAGE, "en-US,en;q=0.9");
        read_limited(request, limit).await
    }
}

/// Send `request` and read at most `limit` bytes of the body.
async fn read_limited(request: reqwest::RequestBuilder, limit: usize) -> Result<Vec<u8>> {
    let mut response = request.timeout(Duration::from_secs(15)).send().await?.error_for_status()?;
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        let room = limit.saturating_sub(body.len());
        body.extend_from_slice(&chunk[..chunk.len().min(room)]);
        if body.len() >= limit {
            break;
        }
    }
    Ok(body)
}
