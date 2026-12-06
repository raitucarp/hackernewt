//! The update notice. At start, and then once a day, HackerNewt asks GitHub
//! for its newest release; a newer one puts a button in the title bar that
//! opens the release page. Nothing is downloaded or installed. Settings →
//! About turns the check off, and skipping hides one version until the next.

use std::time::Duration;

use gpui_kit::{App, AppContext as _, Global};
use hn_sync::Release;

use super::{AppState, prefs};

const SKIPPED: &str = "update.skipped";
const EVERY: Duration = Duration::from_secs(24 * 3600);
/// The version of this build.
pub const RUNNING: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Status {
    #[default]
    Unchecked,
    Checking,
    /// Nothing newer than this build is out.
    Latest,
    Newer(Release),
    /// GitHub could not be reached; the log says why.
    Failed,
}

#[derive(Default)]
struct Updates {
    status: Status,
    /// The tag the user chose to skip.
    skipped: Option<String>,
}

impl Global for Updates {}

pub fn init(cx: &mut App) {
    let skipped = AppState::hub(cx).store().setting::<String>(SKIPPED);
    cx.set_global(Updates { status: Status::Unchecked, skipped });
    cx.spawn(async move |cx| {
        loop {
            cx.update(|cx| {
                if prefs::get(cx).check_updates {
                    check(cx);
                }
            });
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

pub fn status(cx: &App) -> Status {
    cx.try_global::<Updates>().map(|u| u.status.clone()).unwrap_or_default()
}

/// The newer release to point at, unless checking is off or it was skipped.
pub fn offer(cx: &App) -> Option<Release> {
    let updates = cx.try_global::<Updates>()?;
    let Status::Newer(release) = &updates.status else { return None };
    let skipped = updates.skipped.as_deref() == Some(release.tag.as_str());
    (prefs::get(cx).check_updates && !skipped).then(|| release.clone())
}

/// Ask GitHub now, unless a check is already running.
pub fn check(cx: &mut App) {
    if status(cx) == Status::Checking {
        return;
    }
    set_status(Status::Checking, cx);
    let task = AppState::hub(cx).latest_release();
    cx.spawn(async move |cx| {
        let latest = task.await;
        cx.update(|cx| {
            let status = match latest {
                Some(release) if release.is_newer_than(RUNNING) => {
                    log::info!("HackerNewt {} is available (running {RUNNING})", release.version());
                    Status::Newer(release)
                }
                Some(_) => Status::Latest,
                None => Status::Failed,
            };
            set_status(status, cx);
        });
    })
    .detach();
}

/// Stop offering the release shown now, until a newer one comes out.
pub fn skip(cx: &mut App) {
    let Some(release) = offer(cx) else { return };
    log::info!("skipping HackerNewt {}", release.version());
    let store = AppState::hub(cx).store().clone();
    let tag = release.tag.clone();
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(SKIPPED, &tag) {
            log::warn!("could not save the skipped version: {err}");
        }
    })
    .detach();
    cx.global_mut::<Updates>().skipped = Some(release.tag);
    cx.refresh_windows();
}

fn set_status(status: Status, cx: &mut App) {
    cx.global_mut::<Updates>().status = status;
    cx.refresh_windows();
}
