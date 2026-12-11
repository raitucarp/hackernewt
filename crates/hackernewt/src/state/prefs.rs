//! Reading and data preferences, saved as one setting. Changing one
//! applies at once: the sync engine switches mode, avatars redraw, and
//! views observing this global re-measure their rows.

use gpui_kit::{App, AppContext as _, Global};
use hn_api::avatar::AvatarSpec;
use hn_sync::SyncMode;
use serde::{Deserialize, Serialize};

use super::AppState;
pub use super::reading_width::ReadingWidth;

const KEY: &str = "prefs";
pub const MAX_COMMENTS: usize = 10;
pub const MAX_DEPTH: usize = 6;
pub const MAX_COLUMNS: usize = 4;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// Live stream, polling, or paused.
    pub sync: SyncMode,
    /// Top comments shown under each story in a feed (0 hides them).
    pub comments_per_story: usize,
    /// Comments per reply chain, the top comment included.
    pub chain_depth: usize,
    /// Masonry columns for comment cards in feeds and threads.
    pub columns: usize,
    /// Fetch and show link previews (images, descriptions).
    pub link_previews: bool,
    /// Draw the images and videos comments link to under them.
    pub comment_media: bool,
    /// Draw how each story's points grew, beside its points.
    pub trends: bool,
    /// Fill the "Live activity" column with everything changing on HN.
    pub live_activity: bool,
    /// Draw DiceBear faces; off shows initials and downloads nothing.
    pub avatars: bool,
    pub avatar: AvatarSpec,
    /// Ask GitHub once a day whether a newer HackerNewt is out.
    pub check_updates: bool,
    /// A system notification for new inbox replies while in the background.
    pub notify_replies: bool,
    /// A system notification when someone you follow posts, while in the background.
    pub notify_follows: bool,
    /// A system notification when a story climbs fast, while in the background.
    pub notify_rising: bool,
    /// A system notification when a story you watch gets new comments, while in the background.
    pub notify_watching: bool,
    /// A system notification for new highlighted stories, while in the background.
    pub notify_highlights: bool,
    /// A system notification when a story's poster answers in a thread you read.
    pub notify_followups: bool,
    /// Reading mode: show a story's linked article above its comments.
    pub reader: bool,
    /// Feeds leave out the stories you've read.
    pub hide_read: bool,
    /// Feeds leave out the stories another feed showed first this session.
    pub hide_seen: bool,
    /// Threads show their direct replies alone, without the replies under them.
    pub collapse_replies: bool,
    /// Feeds show one line per story instead of cards.
    pub compact_feed: bool,
    /// Threads list their direct replies newest first, not by ranking.
    pub newest_first: bool,
    /// Threads fold the comments posted before your last visit to a line.
    pub fold_read: bool,
    /// Comments of a few words with no replies ("+1") fold to a line.
    pub fold_short: bool,
    /// Hold system notifications from the first hour to the second (local).
    pub quiet_hours: Option<(u8, u8)>,
    /// Per feed, the fewest points a story needs to be shown.
    pub min_points: std::collections::HashMap<hn_api::StoryList, i64>,
    /// Per feed, the most hours old a story may be to be shown.
    pub max_age: std::collections::HashMap<hn_api::StoryList, i64>,
    /// How wide threads and the article reader may grow.
    pub reading_width: ReadingWidth,
    /// Open threads beside the list they were opened from.
    pub split_view: bool,
    /// The left panel's rows in your order, by key (see `left_rows`).
    pub left_order: Vec<String>,
    /// Left panel rows you hid.
    pub left_hidden: Vec<String>,
    /// Points in an hour that count as climbing fast.
    pub rising_gain: i64,
    /// How the Profile Updates page sorts and filters.
    pub people: super::people::People,
    /// Vim-style keys while reading: gg, G, Ctrl+D, Ctrl+U, h, l and / to find.
    pub vim_keys: bool,
    /// The daily digest's hour (local), or `None` for no digest.
    pub digest_hour: Option<u8>,
    /// On Sunday evenings, a notification summing up your week of reading.
    pub weekly_report: bool,
    /// Light or dark by hand, with the system, or by the clock.
    pub theme_auto: crate::theme::auto::Auto,
    /// The hour of the day's offline download (see `morning`); `None`: off.
    pub offline_hour: Option<u8>,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            sync: SyncMode::Stream,
            comments_per_story: 5,
            chain_depth: 3,
            columns: 3,
            link_previews: true,
            comment_media: true,
            trends: true,
            live_activity: true,
            avatars: true,
            avatar: AvatarSpec::default(),
            check_updates: true,
            notify_replies: true,
            notify_follows: true,
            notify_rising: false,
            notify_watching: true,
            notify_highlights: false,
            notify_followups: true,
            reader: false,
            hide_read: false,
            hide_seen: false,
            collapse_replies: false,
            compact_feed: false,
            newest_first: false,
            fold_read: false,
            fold_short: false,
            min_points: Default::default(),
            max_age: Default::default(),
            quiet_hours: None,
            reading_width: ReadingWidth::Full,
            split_view: false,
            left_order: Vec::new(),
            left_hidden: Vec::new(),
            rising_gain: 50,
            people: Default::default(),
            vim_keys: false,
            digest_hour: None,
            weekly_report: true,
            theme_auto: crate::theme::auto::Auto::Manual,
            offline_hour: None,
        }
    }
}

impl Global for Prefs {}

impl Prefs {
    fn clamped(mut self) -> Self {
        self.comments_per_story = self.comments_per_story.min(MAX_COMMENTS);
        self.chain_depth = self.chain_depth.clamp(1, MAX_DEPTH);
        self.columns = self.columns.clamp(1, MAX_COLUMNS);
        self.rising_gain = self.rising_gain.clamp(5, 1000);
        if let SyncMode::Poll { secs } = &mut self.sync {
            *secs = (*secs).clamp(5, 3600);
        }
        self
    }
}

pub fn init(cx: &mut App) {
    let prefs = AppState::hub(cx).store().setting::<Prefs>(KEY).unwrap_or_default().clamped();
    AppState::hub(cx).set_sync_mode(prefs.sync);
    cx.set_global(prefs);
}

pub fn get(cx: &App) -> &Prefs {
    cx.global::<Prefs>()
}

/// Change preferences; saves, applies, and repaints if anything changed.
pub fn update(cx: &mut App, change: impl FnOnce(&mut Prefs)) {
    let before = get(cx).clone();
    let mut next = before.clone();
    change(&mut next);
    let next = next.clamped();
    if next == before {
        return;
    }
    if next.sync != before.sync {
        AppState::hub(cx).set_sync_mode(next.sync);
    }
    let restyled = next.avatar != before.avatar || next.avatars != before.avatars;
    let store = AppState::hub(cx).store().clone();
    let saved = next.clone();
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &saved) {
            log::warn!("could not save preferences: {err}");
        }
    })
    .detach();
    cx.set_global(next);
    if restyled {
        AppState::users(cx).update(cx, |users, cx| users.reset_avatars(cx));
    }
    cx.refresh_windows();
}
