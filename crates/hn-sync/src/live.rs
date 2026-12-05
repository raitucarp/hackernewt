//! Real-time subscriptions bridged to runtime-agnostic channels.

use hn_api::sse::Snapshot;
use hn_api::{ItemId, StoryList, endpoints};

use crate::hub::Hub;

impl Hub {
    /// Live ids of a story list. Every snapshot is also cached.
    pub fn watch_list(&self, list: StoryList) -> flume::Receiver<Snapshot<Vec<ItemId>>> {
        let store = self.store.clone();
        self.watch(endpoints::list(list), move |ids: &Vec<ItemId>| {
            let _ = store.put_list(list, ids);
        })
    }

    /// Ids of items that changed recently (`/v0/updates/items`).
    pub fn watch_updated_items(&self) -> flume::Receiver<Snapshot<Vec<ItemId>>> {
        self.watch(endpoints::updated_items(), |_| {})
    }

    /// Usernames whose profile changed recently (`/v0/updates/profiles`).
    pub fn watch_updated_profiles(&self) -> flume::Receiver<Snapshot<Vec<String>>> {
        self.watch(endpoints::updated_profiles(), |_| {})
    }
}
