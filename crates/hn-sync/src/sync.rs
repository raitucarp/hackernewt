//! How story lists and update feeds stay fresh: a live stream, a poll on a
//! timer, or paused. The mode can change at any time; every subscription
//! follows it without being recreated.

use std::time::Duration;

use futures::StreamExt;
use hn_api::sse::{self, Snapshot, StreamStatus};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::hub::Hub;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncMode {
    /// Server-Sent Events: changes arrive within about a second.
    #[default]
    Stream,
    /// Fetch every `secs` seconds: fewer connections, slower updates.
    Poll { secs: u32 },
    /// No network updates; cached data only.
    Paused,
}

impl Hub {
    pub fn sync_mode(&self) -> SyncMode {
        *self.mode.borrow()
    }

    pub fn set_sync_mode(&self, mode: SyncMode) {
        self.mode.send_replace(mode);
    }

    /// Subscribe to `url` on the sync runtime, honouring the sync mode.
    /// The subscription ends when the receiver is dropped.
    pub(crate) fn watch<T, F>(&self, url: String, on_data: F) -> flume::Receiver<Snapshot<T>>
    where
        T: DeserializeOwned + Send + 'static,
        F: Fn(&T) + Send + Sync + 'static,
    {
        let (tx, rx) = flume::unbounded();
        let (api, mut mode) = (self.api.clone(), self.mode.subscribe());
        let mut online = self.api.reach().subscribe();
        self.rt.spawn(async move {
            let send = |snapshot: Snapshot<T>| {
                if let Snapshot::Data(data) = &snapshot {
                    on_data(data);
                }
                tx.send(snapshot).is_ok()
            };
            if api.fixture().is_some() {
                // Demo data: update feeds first without their newest
                // entries, then whole; held until nobody listens.
                let status = |api: &hn_api::HnClient| Snapshot::Status(if api.reach().is_online() { StreamStatus::Live } else { StreamStatus::Offline });
                send(status(&api));
                if let Ok(Some(early)) = api.get_json::<T>(&format!("{url}{}", hn_api::fixture::EARLY)).await {
                    send(Snapshot::Data(early));
                    tokio::time::sleep(Duration::from_secs(3)).await;
                }
                if let Ok(Some(data)) = api.get_json::<T>(&url).await {
                    send(Snapshot::Data(data));
                }
                while !tx.is_disconnected() {
                    tokio::select! {
                        _ = tokio::time::sleep(Duration::from_secs(5)) => {}
                        _ = online.changed() => {
                            send(status(&api));
                        }
                    }
                }
                return;
            }
            loop {
                let current = *mode.borrow_and_update();
                if current != SyncMode::Paused && !api.reach().is_online() {
                    // Offline: wait for the network instead of retrying.
                    if !send(Snapshot::Status(StreamStatus::Offline)) {
                        return;
                    }
                    tokio::select! {
                        _ = online.wait_for(|on| *on) => {}
                        _ = mode.changed() => {}
                    }
                    continue;
                }
                match current {
                    SyncMode::Stream => {
                        let mut stream = std::pin::pin!(sse::watch_typed::<T>(api.http().clone(), url.clone()));
                        loop {
                            tokio::select! {
                                next = stream.next() => match next {
                                    Some(snapshot) => {
                                        let dropped = matches!(snapshot, Snapshot::Status(StreamStatus::Reconnecting(_)));
                                        if !send(snapshot) {
                                            return;
                                        }
                                        if dropped {
                                            // Did the network go with the link?
                                            let _ = api.max_item().await;
                                        }
                                    }
                                    None => break,
                                },
                                _ = online.changed() => if !api.reach().is_online() { break },
                                _ = mode.changed() => break,
                            }
                        }
                    }
                    SyncMode::Poll { secs } => {
                        if !send(Snapshot::Status(StreamStatus::Polling)) {
                            return;
                        }
                        match api.get_json::<T>(&url).await {
                            Ok(Some(data)) => {
                                if !send(Snapshot::Data(data)) {
                                    return;
                                }
                            }
                            Ok(None) => {}
                            Err(err) => log::debug!("poll of {url} failed: {err}"),
                        }
                        tokio::select! {
                            _ = tokio::time::sleep(Duration::from_secs(u64::from(secs.max(5)))) => {}
                            _ = online.changed() => {}
                            _ = mode.changed() => {}
                        }
                    }
                    SyncMode::Paused => {
                        if !send(Snapshot::Status(StreamStatus::Paused)) || mode.changed().await.is_err() {
                            return;
                        }
                    }
                }
                if tx.is_disconnected() {
                    return;
                }
            }
        });
        rx
    }
}
