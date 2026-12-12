//! All items (stories, comments, jobs) the UI has asked for, kept fresh by
//! the live updates stream. Changes go out as batched [`Changed`] events,
//! and only for items whose content really changed. Stories carry their
//! score history along (see [`hn_cache::history`]).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use gpui_kit::{Context, EventEmitter};
use hn_api::{Item, ItemId};
use hn_cache::Sample;

use super::AppState;
use super::batch::{Batch, Batched, Changed};

#[derive(Default)]
pub struct ItemStore {
    items: HashMap<ItemId, Item>,
    trends: HashMap<ItemId, Arc<[Sample]>>,
    pending: HashSet<ItemId>,
    /// Asked for while online, and Hacker News sent nothing back.
    failed: HashSet<ItemId>,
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

    /// Whether loading `id` failed (it may not exist), last time it was tried.
    pub fn failed(&self, id: ItemId) -> bool {
        self.failed.contains(&id) && !self.items.contains_key(&id)
    }

    /// Try loading `id` again after it failed.
    pub fn retry(&mut self, id: ItemId, cx: &mut Context<Self>) {
        self.failed.remove(&id);
        self.ensure([id], cx);
        self.mark([id], cx);
    }

    /// A store of just `items`, apart from the app's, to build a file from.
    pub fn of(items: impl IntoIterator<Item = Item>) -> Self {
        Self { items: items.into_iter().map(|i| (i.id, i)).collect(), ..Self::default() }
    }

    /// Put `items` in directly, without events, for tests.
    #[cfg(test)]
    pub fn insert_for_test(&mut self, items: impl IntoIterator<Item = Item>) {
        self.items.extend(items.into_iter().map(|i| (i.id, i)));
    }

    /// Every loaded story and poll.
    pub fn stories(&self) -> impl Iterator<Item = &Item> {
        self.items.values().filter(|i| hn_cache::history::tracked(i) && i.title.is_some())
    }

    /// Every loaded item: stories, comments and the rest.
    pub fn all(&self) -> impl Iterator<Item = &Item> {
        self.items.values()
    }

    /// Who posted the story `id` sits under, walking up loaded parents.
    pub fn poster(&self, id: ItemId) -> Option<String> {
        self.story_of(id)?.by.clone()
    }

    /// The story `id` sits under (or `id` itself), walking up loaded parents.
    pub fn story_of(&self, mut id: ItemId) -> Option<&Item> {
        for _ in 0..64 {
            let item = self.items.get(&id)?;
            match item.parent {
                Some(parent) => id = parent,
                None => return Some(item),
            }
        }
        None
    }

    /// Present items among `ids`, in order.
    pub fn many(&self, ids: &[ItemId]) -> Vec<Item> {
        ids.iter().filter_map(|id| self.items.get(id).cloned()).collect()
    }

    /// A story's points and comments over time, oldest first.
    pub fn trend(&self, id: ItemId) -> Option<Arc<[Sample]>> {
        self.trends.get(&id).cloned()
    }

    /// Add items fetched elsewhere; their score history follows.
    pub fn insert(&mut self, items: Vec<Item>, cx: &mut Context<Self>) {
        let untracked: Vec<ItemId> = items.iter().filter(|i| hn_cache::history::tracked(i) && !self.trends.contains_key(&i.id)).map(|i| i.id).collect();
        self.insert_with(items, HashMap::new(), cx);
        if untracked.is_empty() {
            return;
        }
        let trends = AppState::hub(cx).histories(untracked);
        cx.spawn(async move |this, cx| {
            let trends = trends.await;
            let _ = this.update(cx, |this, cx| this.insert_with(Vec::new(), trends, cx));
        })
        .detach();
    }

    fn insert_with(&mut self, items: Vec<Item>, trends: HashMap<ItemId, Vec<Sample>>, cx: &mut Context<Self>) {
        let mut changed = Vec::new();
        for (id, samples) in trends {
            if self.trends.get(&id).map(|t| &t[..]) != Some(&samples[..]) {
                changed.push(id);
                self.trends.insert(id, samples.into());
            }
        }
        for item in items {
            self.pending.remove(&item.id);
            if self.items.get(&item.id) != Some(&item) {
                changed.push(item.id);
                if let Some(before) = self.items.insert(item.id, item.clone()) {
                    super::edits::note(&before, &item, cx);
                    super::retitled::note(&before, &item, cx);
                }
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
            let trends = hub.histories(missing.clone()).await;
            let _ = this.update(cx, |this, cx| this.insert_with(cached, trends, cx));
            let fresh = hub.items(missing.clone()).await;
            let trends = hub.histories(missing.clone()).await;
            let _ = this.update(cx, |this, cx| {
                for id in &missing {
                    this.pending.remove(id);
                }
                if !crate::ui::offline_note::offline(cx) {
                    let gone: Vec<ItemId> = missing.iter().copied().filter(|id| !fresh.iter().any(|item| item.id == *id) && !this.items.contains_key(id)).collect();
                    this.failed.extend(gone.iter().copied());
                    this.mark(gone, cx);
                }
                this.insert_with(fresh, trends, cx);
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
            let fresh = hub.items(known.clone()).await;
            let trends = hub.histories(known).await;
            let _ = this.update(cx, |this, cx| this.insert_with(fresh, trends, cx));
        })
        .detach();
    }
}
