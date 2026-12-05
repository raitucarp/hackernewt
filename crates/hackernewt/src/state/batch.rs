//! Coalesced change notifications: the reactivity backbone.
//!
//! Stores never call `notify` for data. They mark the keys that changed
//! and, at most once per [`FLUSH`], emit one [`Changed`] event carrying the
//! whole set. Views subscribe and re-render only when the set touches what
//! they show, so a burst of live updates costs one cheap check per view
//! instead of a full-window repaint per item.

use std::collections::HashSet;
use std::hash::Hash;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::{Context, EventEmitter, Subscription, Task};

use super::AppState;

/// Longest a change waits before views hear about it (about 12 per second).
pub const FLUSH: Duration = Duration::from_millis(80);

/// The keys that changed since the last flush.
#[derive(Debug, Clone)]
pub struct Changed<K>(pub Arc<HashSet<K>>);

impl<K: Eq + Hash> Changed<K> {
    pub fn touches<'a>(&self, keys: impl IntoIterator<Item = &'a K>) -> bool
    where
        K: 'a,
    {
        keys.into_iter().any(|key| self.0.contains(key))
    }
}

pub struct Batch<K> {
    dirty: HashSet<K>,
    flush: Option<Task<()>>,
}

impl<K> Default for Batch<K> {
    fn default() -> Self {
        Self { dirty: HashSet::new(), flush: None }
    }
}

/// A store that reports changes through a [`Batch`].
pub trait Batched<K: Eq + Hash + Clone + 'static>: EventEmitter<Changed<K>> + Sized + 'static {
    fn batch(&mut self) -> &mut Batch<K>;

    /// Record changed keys; the event follows within [`FLUSH`].
    fn mark(&mut self, keys: impl IntoIterator<Item = K>, cx: &mut Context<Self>) {
        let batch = self.batch();
        batch.dirty.extend(keys);
        if batch.dirty.is_empty() || batch.flush.is_some() {
            return;
        }
        batch.flush = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FLUSH).await;
            let _ = this.update(cx, |this, cx| {
                let batch = this.batch();
                batch.flush = None;
                let keys = std::mem::take(&mut batch.dirty);
                if !keys.is_empty() {
                    cx.emit(Changed(Arc::new(keys)));
                }
            });
        }));
    }
}

/// Repaint a view when avatars, profiles or link previews arrive. These
/// are batched too, so a burst of downloads is a few repaints at most.
pub fn on_media<T: 'static>(cx: &mut Context<T>) -> [Subscription; 2] {
    [cx.subscribe(&AppState::users(cx), |_, _, _: &Changed<String>, cx| cx.notify()), cx.subscribe(&AppState::previews(cx), |_, _, _: &Changed<String>, cx| cx.notify())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touches_only_shared_keys() {
        let changed = Changed(Arc::new(HashSet::from([1u64, 2])));
        assert!(changed.touches(&[5, 2]));
        assert!(!changed.touches(&[7]));
        assert!(!changed.touches(&[]));
    }
}
