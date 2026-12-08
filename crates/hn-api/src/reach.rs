//! Whether Hacker News answers. Every API request through [`HnClient`]
//! reports how it went: any reply means online; no connection, or no
//! reply in time, means offline. Other failures say nothing either way.
//!
//! [`HnClient`]: crate::HnClient

use std::sync::Arc;

use tokio::sync::watch;

/// Shared online/offline state; clones see the same value.
#[derive(Clone)]
pub struct Reach(Arc<watch::Sender<bool>>);

impl Default for Reach {
    fn default() -> Self {
        Self(Arc::new(watch::channel(true).0))
    }
}

impl Reach {
    pub fn is_online(&self) -> bool {
        *self.0.borrow()
    }

    /// Follow changes; each value differs from the one before.
    pub fn subscribe(&self) -> watch::Receiver<bool> {
        self.0.subscribe()
    }

    pub fn set(&self, online: bool) {
        self.0.send_if_modified(|now| std::mem::replace(now, online) != online);
    }

    /// Note how sending a request went.
    pub fn note<T>(&self, sent: &Result<T, reqwest::Error>) {
        match sent {
            Ok(_) => self.set(true),
            Err(err) if err.is_connect() || err.is_timeout() => self.set(false),
            Err(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_are_sent_once() {
        let reach = Reach::default();
        let mut seen = reach.subscribe();
        reach.set(true);
        assert!(!seen.has_changed().unwrap());
        reach.set(false);
        assert!(seen.has_changed().unwrap());
        assert!(!*seen.borrow_and_update());
        reach.note::<()>(&Ok(()));
        assert!(reach.is_online());
    }
}
