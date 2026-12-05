//! The live jobs feed: list stream → item fetch → title parsing, all on the
//! sync runtime so the UI thread only receives finished entries.

use std::collections::HashMap;

use futures::StreamExt;
use hn_api::sse::Snapshot;
use hn_api::{Item, ItemId, StoryList};
use hn_jobs::JobPosting;

use crate::hub::Hub;

/// A job item with its parsed title.
#[derive(Debug, Clone, PartialEq)]
pub struct JobEntry {
    pub item: Item,
    pub posting: JobPosting,
    pub saved: bool,
}

impl Hub {
    /// Live job entries: cached entries first, then one batch per change.
    pub fn watch_jobs(&self) -> flume::Receiver<Snapshot<Vec<JobEntry>>> {
        let (tx, rx) = flume::unbounded();
        let hub = self.clone();
        let ids_rx = self.watch_list(StoryList::Job);
        self.rt.spawn(async move {
            let mut known: HashMap<ItemId, Item> = HashMap::new();
            let cached_ids = hub.cached_list(StoryList::Job).await;
            if !cached_ids.is_empty() {
                let items = hub.cached_items(cached_ids.clone()).await;
                known.extend(items.into_iter().map(|i| (i.id, i)));
                let _ = tx.send(Snapshot::Data(hub.entries(&cached_ids, &known)));
            }
            let mut stream = ids_rx.into_stream();
            while let Some(snapshot) = stream.next().await {
                let ids = match snapshot {
                    Snapshot::Status(s) => {
                        if tx.send(Snapshot::Status(s)).is_err() {
                            return;
                        }
                        continue;
                    }
                    Snapshot::Data(ids) => ids,
                };
                // Refresh everything: scores and texts change, ids rarely.
                let fresh = hub.items(ids.clone()).await;
                known.extend(fresh.into_iter().map(|i| (i.id, i)));
                if tx.send(Snapshot::Data(hub.entries(&ids, &known))).is_err() {
                    return;
                }
            }
        });
        rx
    }

    /// Flip the saved flag of a job; returns the new state.
    pub fn toggle_saved_job(&self, id: ItemId) -> bool {
        self.store.toggle_saved_job(id).unwrap_or(false)
    }

    fn entries(&self, ids: &[ItemId], known: &HashMap<ItemId, Item>) -> Vec<JobEntry> {
        let saved = self.store.saved_jobs();
        ids.iter()
            .filter_map(|id| known.get(id))
            .filter(|item| item.is_visible())
            .map(|item| JobEntry { posting: hn_jobs::parse_title(item.title()), saved: saved.contains(&item.id), item: item.clone() })
            .collect()
    }
}
