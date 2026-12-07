//! What the inbox keeps between runs, saved as one setting.

use gpui_kit::{App, AppContext as _};
use serde::{Deserialize, Serialize};

use super::get;
use crate::state::AppState;

const KEY: &str = "inbox";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Saved {
    /// Chosen on the Inbox page; `None` follows the signed-in account.
    pub name: Option<String>,
    /// Whose replies `seen` and `alerted` refer to.
    pub seen_for: String,
    /// Time of the newest reply already seen, Unix seconds.
    pub seen: i64,
    /// Time of the newest reply a system notification was shown for.
    pub alerted: i64,
}

impl Saved {
    /// What was saved last time, or a fresh start.
    pub fn load(cx: &App) -> Self {
        AppState::hub(cx).store().setting(KEY).unwrap_or_default()
    }

    /// Start over for `name`: what is already there is not news.
    pub fn restart(&mut self, name: &str, now: i64) {
        self.seen_for = name.to_string();
        self.seen = now;
        self.alerted = now;
    }

    /// Replies newer than both the last seen and the last notified one; the
    /// watermark moves past them. `replies` holds ids and times, newest first.
    pub fn take_news(&mut self, replies: &[(u64, i64)]) -> Vec<u64> {
        let since = self.seen.max(self.alerted);
        let news: Vec<u64> = replies.iter().filter(|(_, time)| *time > since).map(|(id, _)| *id).collect();
        if let Some((_, newest)) = replies.first() {
            self.alerted = self.alerted.max(*newest);
        }
        news
    }
}

/// Write the current state in the background.
pub(super) fn save(cx: &mut App) {
    let (store, saved) = (AppState::hub(cx).store().clone(), get(cx).saved.clone());
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &saved) {
            log::warn!("could not save the inbox state: {err}");
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn news_is_newer_than_seen_and_alerted() {
        let mut saved = Saved::default();
        saved.restart("me", 100);
        assert!(saved.take_news(&[(1, 90)]).is_empty(), "older than the start");
        assert_eq!(saved.take_news(&[(3, 130), (2, 110), (1, 90)]), [3, 2]);
        assert_eq!(saved.alerted, 130);
        assert!(saved.take_news(&[(3, 130), (2, 110)]).is_empty(), "each reply only once");
        saved.seen = 200;
        assert!(saved.take_news(&[(4, 150)]).is_empty(), "already read");
    }
}
