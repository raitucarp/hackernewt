//! Live lists that do not move under the reader: the first batch shows at
//! once, later arrivals wait behind a "new updates" pill until asked for.

use std::collections::HashSet;
use std::hash::Hash;

/// What a view shows of a live list, and how many newer entries wait.
#[derive(Debug, Clone)]
pub struct Held<T> {
    shown: Vec<T>,
    seen: HashSet<T>,
    waiting: usize,
}

impl<T> Default for Held<T> {
    fn default() -> Self {
        Self { shown: Vec::new(), seen: HashSet::new(), waiting: 0 }
    }
}

impl<T: Clone + Eq + Hash> Held<T> {
    /// A view that starts with `latest` already on screen.
    pub fn new(latest: &[T]) -> Self {
        let mut held = Self::default();
        held.take(latest);
        held
    }

    pub fn shown(&self) -> &[T] {
        &self.shown
    }

    /// Entries newer than the ones on screen.
    pub fn waiting(&self) -> usize {
        self.waiting
    }

    /// The live list changed to `latest`. Shown straight away when nothing
    /// is on screen yet (returns true); otherwise only counted.
    pub fn offer(&mut self, latest: &[T]) -> bool {
        if self.shown.is_empty() {
            self.take(latest);
            return !self.shown.is_empty();
        }
        self.waiting = latest.iter().filter(|entry| !self.seen.contains(entry)).count();
        false
    }

    /// Show `latest` as it is now.
    pub fn take(&mut self, latest: &[T]) {
        self.shown = latest.to_vec();
        self.seen.extend(latest.iter().cloned());
        self.waiting = 0;
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_batch_shows_later_ones_wait() {
        let mut held = Held::default();
        assert!(held.offer(&[3, 2, 1]));
        assert_eq!(held.shown(), &[3, 2, 1]);
        assert!(!held.offer(&[5, 4, 3, 2]));
        assert_eq!((held.shown(), held.waiting()), (&[3, 2, 1][..], 2));
        held.take(&[5, 4, 3, 2]);
        assert_eq!((held.shown(), held.waiting()), (&[5, 4, 3, 2][..], 0));
        // Something seen once does not count as new when it comes back.
        assert!(!held.offer(&[1, 5]));
        assert_eq!(held.waiting(), 0);
    }
}
