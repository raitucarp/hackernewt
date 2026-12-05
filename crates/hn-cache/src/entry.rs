use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// Current Unix time in seconds.
pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or_default()
}

/// A cached value with the moment it was fetched.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stamped<T> {
    pub fetched_at: i64,
    pub value: T,
}

impl<T> Stamped<T> {
    pub fn new(value: T) -> Self {
        Self { fetched_at: now(), value }
    }

    /// Age in seconds.
    pub fn age(&self) -> i64 {
        (now() - self.fetched_at).max(0)
    }

    /// True while younger than `max_age`.
    pub fn is_fresh(&self, max_age: Duration) -> bool {
        self.age() < max_age.as_secs() as i64
    }
}
