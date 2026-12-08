//! Long-lived, self-healing Firebase subscriptions.

use std::time::Duration;

use futures::channel::mpsc;
use futures::{Stream, StreamExt};
use reqwest::header::ACCEPT;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::event::FirebaseEvent;
use super::parser::SseParser;
use super::tree::FirebaseTree;

/// Firebase sends `keep-alive` every ~30 s; silence beyond this is a dead link.
const IDLE_TIMEOUT: Duration = Duration::from_secs(75);
const MAX_BACKOFF_SECS: u64 = 60;

/// Connection state of a subscription.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamStatus {
    Connecting,
    Live,
    /// Waiting before reconnect attempt `n`.
    Reconnecting(u32),
    /// Fetching on a timer instead of streaming.
    Polling,
    /// Updates turned off by the user.
    Paused,
    /// Hacker News does not answer; waiting for the network to return.
    Offline,
}

/// What a subscription yields: status changes and full snapshots.
#[derive(Debug, Clone)]
pub enum Snapshot<T> {
    Status(StreamStatus),
    Data(T),
}

/// Subscribe to `url`; yields the complete value after every change.
///
/// Runs on the ambient Tokio runtime and reconnects with exponential
/// backoff. Dropping the stream ends the subscription.
pub fn watch(http: reqwest::Client, url: String) -> impl Stream<Item = Snapshot<Value>> {
    let (tx, rx) = mpsc::unbounded();
    tokio::spawn(run(http, url, tx));
    rx
}

/// Like [`watch`] but decodes snapshots into `T`, skipping undecodable ones.
pub fn watch_typed<T>(http: reqwest::Client, url: String) -> impl Stream<Item = Snapshot<T>>
where
    T: DeserializeOwned + Send + 'static,
{
    watch(http, url).filter_map(|snap| async move {
        match snap {
            Snapshot::Status(s) => Some(Snapshot::Status(s)),
            Snapshot::Data(v) => serde_json::from_value(v).ok().map(Snapshot::Data),
        }
    })
}

type Tx = mpsc::UnboundedSender<Snapshot<Value>>;

async fn run(http: reqwest::Client, url: String, tx: Tx) {
    let mut attempt = 0u32;
    loop {
        if tx.unbounded_send(Snapshot::Status(StreamStatus::Connecting)).is_err() {
            return;
        }
        match session(&http, &url, &tx, &mut attempt).await {
            Ok(()) => return, // receiver dropped
            Err(err) => log::warn!("stream {url} dropped: {err}"),
        }
        attempt += 1;
        if tx.unbounded_send(Snapshot::Status(StreamStatus::Reconnecting(attempt))).is_err() {
            return;
        }
        let wait = 2u64.saturating_pow(attempt.min(6)).min(MAX_BACKOFF_SECS);
        tokio::time::sleep(Duration::from_secs(wait)).await;
    }
}

/// One connection. `Ok` means the consumer went away; `Err` means reconnect.
async fn session(http: &reqwest::Client, url: &str, tx: &Tx, attempt: &mut u32) -> Result<(), String> {
    let mut response = http.get(url).header(ACCEPT, "text/event-stream").send().await.and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?;
    let mut parser = SseParser::new();
    let mut tree = FirebaseTree::default();
    let mut live = false;
    loop {
        let chunk = tokio::time::timeout(IDLE_TIMEOUT, response.chunk())
            .await
            .map_err(|_| "idle timeout".to_string())?
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "server closed the stream".to_string())?;
        let mut changed = false;
        for msg in parser.push(&chunk) {
            let event = FirebaseEvent::decode(&msg).map_err(|e| e.to_string())?;
            match &event {
                FirebaseEvent::Cancel(why) => return Err(format!("cancelled: {why}")),
                FirebaseEvent::AuthRevoked => return Err("auth revoked".into()),
                _ => changed |= tree.apply(&event),
            }
            if !live {
                live = true;
                *attempt = 0;
                if tx.unbounded_send(Snapshot::Status(StreamStatus::Live)).is_err() {
                    return Ok(());
                }
            }
        }
        // Coalesce every event of one network chunk into one snapshot.
        if changed && tx.unbounded_send(Snapshot::Data(tree.value().clone())).is_err() {
            return Ok(());
        }
        if tx.is_closed() {
            return Ok(());
        }
    }
}
