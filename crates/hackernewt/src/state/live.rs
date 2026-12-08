//! Real-time hub: owns the `updates/items` and `updates/profiles` streams,
//! keeps on-screen items and users fresh, and re-broadcasts the changes.

use gpui_kit::{Context, Entity, EventEmitter, Task};
use hn_api::ItemId;
use hn_sync::{Hub, Snapshot, StreamStatus};

use super::{ItemStore, UserStore};

/// Most recent changed items kept, newest first.
const RECENT: usize = 120;

#[derive(Debug, Clone)]
pub enum LiveEvent {
    Items(Vec<ItemId>),
    /// The list of recently updated profiles changed.
    Profiles,
}

pub struct LiveHub {
    pub profiles: Vec<String>,
    /// Items changed lately, newest first, each once.
    pub recent: Vec<ItemId>,
    pub items_status: StreamStatus,
    pub profiles_status: StreamStatus,
    /// Whether Hacker News answers; off shows the offline badge.
    pub online: bool,
    _tasks: Vec<Task<()>>,
}

impl EventEmitter<LiveEvent> for LiveHub {}

impl LiveHub {
    pub fn new(hub: &Hub, items: Entity<ItemStore>, users: Entity<UserStore>, cx: &mut Context<Self>) -> Self {
        let item_rx = hub.watch_updated_items();
        let profile_rx = hub.watch_updated_profiles();
        let item_task = cx.spawn(async move |this, cx| {
            while let Ok(snapshot) = item_rx.recv_async().await {
                let alive = this.update(cx, |this, cx| match snapshot {
                    Snapshot::Status(status) => {
                        this.items_status = status;
                        cx.notify();
                    }
                    Snapshot::Data(ids) => {
                        items.update(cx, |store, cx| store.refresh(&ids, cx));
                        this.remember(&ids);
                        cx.emit(LiveEvent::Items(ids));
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        let profile_task = cx.spawn(async move |this, cx| {
            while let Ok(snapshot) = profile_rx.recv_async().await {
                // Status changes notify; data goes out as an event so only
                // views that show profiles repaint.
                let alive = this.update(cx, |this, cx| match snapshot {
                    Snapshot::Status(status) => {
                        this.profiles_status = status;
                        cx.notify();
                    }
                    Snapshot::Data(names) => {
                        users.update(cx, |store, cx| store.refresh(&names, cx));
                        this.profiles = names;
                        cx.emit(LiveEvent::Profiles);
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        let online_rx = hub.watch_online();
        let online_task = cx.spawn(async move |this, cx| {
            while let Ok(online) = online_rx.recv_async().await {
                if this.update(cx, |this, cx| this.set_online(online, cx)).is_err() {
                    break;
                }
            }
        });
        let tasks = vec![item_task, profile_task, online_task];
        Self { profiles: Vec::new(), recent: Vec::new(), items_status: StreamStatus::Connecting, profiles_status: StreamStatus::Connecting, online: hub.is_online(), _tasks: tasks }
    }

    fn set_online(&mut self, online: bool, cx: &mut Context<Self>) {
        if self.online != online {
            log::info!("{}", if online { "Hacker News answers again" } else { "offline: Hacker News does not answer" });
            self.online = online;
            cx.notify();
        }
    }

    /// Put `ids` at the front of [`Self::recent`], newest first.
    fn remember(&mut self, ids: &[ItemId]) {
        let mut fresh: Vec<ItemId> = ids.to_vec();
        fresh.sort_unstable_by(|a, b| b.cmp(a));
        fresh.dedup();
        self.recent.retain(|id| !fresh.contains(id));
        fresh.append(&mut self.recent);
        fresh.truncate(RECENT);
        self.recent = fresh;
    }
}
