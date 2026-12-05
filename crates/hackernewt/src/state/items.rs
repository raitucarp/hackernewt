//! All items (stories, comments, jobs) the UI has asked for, kept fresh by
//! the live updates stream. Changes go out as batched [`Changed`] events,
//! and only for items whose content really changed.

use std::collections::{HashMap, HashSet};

use gpui_kit::{Context, EventEmitter};
use hn_api::{Item, ItemId};

use super::AppState;
use super::batch::{Batch, Batched, Changed};

#[derive(Default)]
pub struct ItemStore {
    items: HashMap<ItemId, Item>,
    pending: HashSet<ItemId>,
    batch: Batch<ItemId>,
}

impl EventEmitter<Changed<ItemId>> for ItemStore {}

impl Batched<ItemId> for ItemStore {
    fn batch(&mut self) -> &mut Batch<ItemId> {
        &mut self.batch
    }
}

impl ItemStore {
    pub fn get(&self, id: ItemId) -> Option<&Item> {
        self.items.get(&id)
    }

    /// Present items among `ids`, in order.
    pub fn many(&self, ids: &[ItemId]) -> Vec<Item> {
        ids.iter().filter_map(|id| self.items.get(id).cloned()).collect()
    }

    pub fn insert(&mut self, items: Vec<Item>, cx: &mut Context<Self>) {
        let mut changed = Vec::new();
        for item in items {
            self.pending.remove(&item.id);
            if self.items.get(&item.id) != Some(&item) {
                changed.push(item.id);
                self.items.insert(item.id, item);
            }
        }
        self.mark(changed, cx);
    }

    /// Load items not yet known: cached copies first, then fresh ones.
    pub fn ensure(&mut self, ids: impl IntoIterator<Item = ItemId>, cx: &mut Context<Self>) {
        let missing: Vec<ItemId> = ids.into_iter().filter(|id| !self.items.contains_key(id) && !self.pending.contains(id)).collect();
        if missing.is_empty() {
            return;
        }
        self.pending.extend(missing.iter().copied());
        let hub = AppState::hub(cx).clone();
        cx.spawn(async move |this, cx| {
            let cached = hub.cached_items(missing.clone()).await;
            let _ = this.update(cx, |this, cx| this.insert(cached, cx));
            let fresh = hub.items(missing.clone()).await;
            let _ = this.update(cx, |this, cx| {
                for id in &missing {
                    this.pending.remove(id);
                }
                this.insert(fresh, cx);
            });
        })
        .detach();
    }

    /// Re-fetch the subset of `ids` that is already on screen somewhere.
    pub fn refresh(&mut self, ids: &[ItemId], cx: &mut Context<Self>) {
        let known: Vec<ItemId> = ids.iter().copied().filter(|id| self.items.contains_key(id)).collect();
        if known.is_empty() {
            return;
        }
        let hub = AppState::hub(cx).clone();
        cx.spawn(async move |this, cx| {
            let fresh = hub.items(known).await;
            let _ = this.update(cx, |this, cx| this.insert(fresh, cx));
        })
        .detach();
    }
}
