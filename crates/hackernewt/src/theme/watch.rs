//! Live-reload the user's themes folder, IDE style: save a theme file and
//! the app repaints with it. A cheap poll (names, sizes, mtimes) avoids a
//! platform file-watcher dependency.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use gpui_kit::{App, AppContext as _};

use super::registry::ThemeRegistry;

const INTERVAL: Duration = Duration::from_secs(2);

type Fingerprint = Vec<(PathBuf, u64, Option<SystemTime>)>;

fn fingerprint(folder: &Path) -> Fingerprint {
    let mut entries: Fingerprint = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext.eq_ignore_ascii_case("json")))
        .filter_map(|entry| {
            let meta = entry.metadata().ok()?;
            Some((entry.path(), meta.len(), meta.modified().ok()))
        })
        .collect();
    entries.sort();
    entries
}

pub fn start(cx: &mut App) {
    let folder = ThemeRegistry::global(cx).folder.clone();
    cx.spawn(async move |cx| {
        let scan = |folder: PathBuf| async move { fingerprint(&folder) };
        let mut last = cx.background_spawn(scan(folder.clone())).await;
        loop {
            cx.background_executor().timer(INTERVAL).await;
            let now = cx.background_spawn(scan(folder.clone())).await;
            if now != last {
                last = now;
                log::info!("themes folder changed; reloading");
                cx.update(super::reload);
            }
        }
    })
    .detach();
}
