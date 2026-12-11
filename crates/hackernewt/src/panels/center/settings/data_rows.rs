//! The Real-time and Reading cards of Data & sync: how fresh data arrives
//! (live stream, polling, paused) and how much each feed shows.

use gpui_kit::prelude::*;
use gpui_kit::{App, Div};
use hn_sync::SyncMode;

use super::controls::{card, row, segmented, stepper, switch};
use crate::state::prefs::{self, MAX_COLUMNS, MAX_COMMENTS, MAX_DEPTH, Prefs};
use crate::theme::Palette;

/// Poll intervals offered, in seconds.
const INTERVALS: [u32; 9] = [10, 15, 30, 60, 120, 300, 600, 1800, 3600];

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Stream,
    Poll,
    Paused,
}

fn interval(secs: u32) -> String {
    match secs {
        s if s < 60 => format!("{s} s"),
        s if s < 3600 => format!("{} min", s / 60),
        _ => "1 hour".into(),
    }
}

/// The next preset above or below `secs`.
fn step(secs: u32, up: bool) -> u32 {
    if up {
        INTERVALS.into_iter().find(|s| *s > secs).unwrap_or(INTERVALS[INTERVALS.len() - 1])
    } else {
        INTERVALS.into_iter().rev().find(|s| *s < secs).unwrap_or(INTERVALS[0])
    }
}

fn set(change: impl Fn(&mut Prefs) + 'static) -> impl Fn(&mut App) + 'static {
    move |cx| prefs::update(cx, |p| change(p))
}

/// Live stream / polling / paused, the poll interval and the live column.
pub(super) fn sync_card(prefs: &Prefs, p: &Palette) -> Div {
    let mode = match prefs.sync {
        SyncMode::Stream => Mode::Stream,
        SyncMode::Poll { .. } => Mode::Poll,
        SyncMode::Paused => Mode::Paused,
    };
    let about = match prefs.sync {
        SyncMode::Stream => "Server-Sent Events: rankings, scores and comments update within a second.".to_string(),
        SyncMode::Poll { secs } => format!("Fetches every {}. Fewer open connections; good on metered networks.", interval(secs)),
        SyncMode::Paused => "Nothing is fetched in the background; cached data stays on screen.".to_string(),
    };
    let modes = [(Mode::Stream, "Live stream"), (Mode::Poll, "Polling"), (Mode::Paused, "Paused")];
    let mut sync_rows = vec![
        row(
            "Updates",
            about,
            segmented("sync-mode", &modes, &mode, p, |mode, cx| {
                prefs::update(cx, |p| {
                    p.sync = match (mode, p.sync) {
                        (Mode::Stream, _) => SyncMode::Stream,
                        (Mode::Poll, SyncMode::Poll { secs }) => SyncMode::Poll { secs },
                        (Mode::Poll, _) => SyncMode::Poll { secs: 60 },
                        (Mode::Paused, _) => SyncMode::Paused,
                    }
                })
            }),
            p,
        )
        .into_any_element(),
    ];
    if let SyncMode::Poll { secs } = prefs.sync {
        sync_rows.push(
            row(
                "Poll every",
                "How often lists and updates are fetched.",
                stepper(
                    "poll-secs",
                    interval(secs),
                    p,
                    set(move |p| p.sync = SyncMode::Poll { secs: step(secs, false) }),
                    set(move |p| p.sync = SyncMode::Poll { secs: step(secs, true) }),
                ),
                p,
            )
            .into_any_element(),
        );
    }
    let live = prefs.live_activity;
    sync_rows.push(
        row("Live activity column", "Every new story and comment on HN, as it happens.", switch("live-activity", live, p, set(move |p| p.live_activity = !live)), p)
            .into_any_element(),
    );
    card(sync_rows, p)
}

/// How many comments, how deep, how many columns, link previews, pictures,
/// one-line replies, stories seen in another feed, trends.
pub(super) fn reading_card(prefs: &Prefs, p: &Palette) -> Div {
    let (count, depth, previews, cols, trends) = (prefs.comments_per_story, prefs.chain_depth, prefs.link_previews, prefs.columns, prefs.trends);
    let (pictures, seen, short) = (prefs.comment_media, prefs.hide_seen, prefs.fold_short);
    let shown = if count == 0 { "Off".to_string() } else { count.to_string() };
    card(
        [
            row(
                "Comments under each story",
                "Top comments shown in feeds. Fewer is faster.",
                stepper("per-story", shown, p, set(move |p| p.comments_per_story = count.saturating_sub(1)), set(move |p| p.comments_per_story = (count + 1).min(MAX_COMMENTS))),
                p,
            )
            .into_any_element(),
            row(
                "Reply chain depth",
                "Replies followed under each top comment.",
                stepper(
                    "chain-depth",
                    depth.to_string(),
                    p,
                    set(move |p| p.chain_depth = depth.saturating_sub(1).max(1)),
                    set(move |p| p.chain_depth = (depth + 1).min(MAX_DEPTH)),
                ),
                p,
            )
            .into_any_element(),
            row(
                "Comment columns",
                "Masonry columns for comments in feeds and threads.",
                stepper("columns", cols.to_string(), p, set(move |p| p.columns = cols.saturating_sub(1).max(1)), set(move |p| p.columns = (cols + 1).min(MAX_COLUMNS))),
                p,
            )
            .into_any_element(),
            row("Link previews", "Images and descriptions from linked pages.", switch("link-previews", previews, p, set(move |p| p.link_previews = !previews)), p)
                .into_any_element(),
            row(
                "Pictures in comments",
                "Images a comment links to, and thumbnails of YouTube videos, under the comment. They come from the sites the links point to.",
                switch("comment-media", pictures, p, set(move |p| p.comment_media = !pictures)),
                p,
            )
            .into_any_element(),
            row(
                "Fold one-line replies",
                "Comments of four words or fewer that nobody answered, like \"+1\" or \"Thanks!\", fold to a line. Show opens one.",
                switch("fold-short", short, p, set(move |p| p.fold_short = !short)),
                p,
            )
            .into_any_element(),
            row(
                "Only new to this feed",
                "Leave out the stories another feed showed you first, so moving from Top to Best shows only what you haven't seen yet. Until you quit.",
                switch("hide-seen", seen, p, set(move |p| p.hide_seen = !seen)),
                p,
            )
            .into_any_element(),
            row("Score trends", "A small line beside each story's points showing how they grew.", switch("trends", trends, p, set(move |p| p.trends = !trends)), p)
                .into_any_element(),
        ],
        p,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poll_steps_walk_the_presets() {
        assert_eq!(step(60, true), 120);
        assert_eq!(step(60, false), 30);
        assert_eq!(step(10, false), 10);
        assert_eq!(step(3600, true), 3600);
        assert_eq!(step(45, true), 60);
    }
}
