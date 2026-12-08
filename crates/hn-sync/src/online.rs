//! Online or offline. Every API request reports whether Hacker News
//! answered (see [`hn_api::reach`]). Once it stops answering, live streams
//! wait instead of reconnecting, and one quiet check asks again, at first
//! after a few seconds and then less often, until it answers.

use std::time::Duration;

use crate::hub::Hub;

const FIRST_CHECK: Duration = Duration::from_secs(5);
const MAX_CHECK: Duration = Duration::from_secs(60);

impl Hub {
    /// Whether Hacker News answered the last request.
    pub fn is_online(&self) -> bool {
        self.api.reach().is_online()
    }

    /// The online state now, then every change.
    pub fn watch_online(&self) -> flume::Receiver<bool> {
        let (tx, rx) = flume::unbounded();
        let mut online = self.api.reach().subscribe();
        self.rt.spawn(async move {
            loop {
                let now = *online.borrow_and_update();
                if tx.send_async(now).await.is_err() || online.changed().await.is_err() {
                    return;
                }
            }
        });
        rx
    }

    /// Ask Hacker News now whether it answers.
    pub fn check_online(&self) {
        let api = self.api.clone();
        self.rt.spawn(async move {
            let _ = api.max_item().await;
        });
    }

    /// Demo mode: look offline (demo data still shows).
    pub fn show_offline(&self) {
        self.api.reach().set(false);
    }

    /// While offline, check back with growing gaps until Hacker News answers.
    pub(crate) fn schedule_online_checks(&self) {
        if self.is_demo() {
            return;
        }
        let api = self.api.clone();
        let mut online = api.reach().subscribe();
        self.rt.spawn(async move {
            loop {
                if online.wait_for(|on| !on).await.is_err() {
                    return;
                }
                let mut gap = FIRST_CHECK;
                while !api.reach().is_online() {
                    tokio::select! {
                        _ = tokio::time::sleep(gap) => {}
                        _ = online.wait_for(|on| *on) => break,
                    }
                    let _ = api.max_item().await;
                    gap = (gap * 2).min(MAX_CHECK);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use hn_api::StoryList;
    use hn_api::sse::{Snapshot, StreamStatus};
    use hn_cache::AppPaths;

    use super::*;
    use crate::SyncMode;

    #[test]
    fn offline_streams_wait_instead_of_connecting() {
        let root = std::env::temp_dir().join(format!("hn-online-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let hub = Hub::start_at(AppPaths::under(&root)).unwrap();
        let online = hub.watch_online();
        assert_eq!(online.recv_timeout(Duration::from_secs(5)), Ok(true));

        hub.api.reach().set(false);
        assert_eq!(online.recv_timeout(Duration::from_secs(5)), Ok(false));
        let list = hub.watch_list(StoryList::Top);
        let first = list.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(matches!(first, Snapshot::Status(StreamStatus::Offline)));
        assert!(list.recv_timeout(Duration::from_millis(300)).is_err(), "no connection while offline");

        // Pausing still works offline, and nothing connects after it.
        hub.set_sync_mode(SyncMode::Paused);
        let next = list.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(matches!(next, Snapshot::Status(StreamStatus::Paused)));
        drop((list, online, hub));
        let _ = std::fs::remove_dir_all(root);
    }
}
