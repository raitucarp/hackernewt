//! Sync through a folder: point HackerNewt at a folder that something else
//! keeps in step between your computers (Dropbox, Syncthing, iCloud Drive,
//! a network share). Each computer writes its own file there,
//! `<computer>.hackernewt-sync.json`, with your saved posts and collections
//! (Read later too), notes, follows, saved searches, feeds and reading
//! history (see [`snapshot`]), and adds what the other computers' files
//! hold. Checked every two minutes and when you press Sync now.

pub mod snapshot;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui_kit::{App, AppContext as _, BorrowAppContext as _, Global};
use snapshot::Snapshot;

use super::AppState;

const FOLDER_KEY: &str = "sync.folder";
const DEVICE_KEY: &str = "sync.device";
/// Each other computer's file, by name, and the `at` of it last added.
const SEEN_KEY: &str = "sync.seen";
const SUFFIX: &str = ".hackernewt-sync.json";
const EVERY: Duration = Duration::from_secs(120);

/// How the last sync went.
#[derive(Clone, Debug, Default)]
pub struct Status {
    pub synced: Option<i64>,
    /// Other computers with a file in the folder.
    pub others: usize,
    /// Things the last sync added here.
    pub added: usize,
    pub error: Option<String>,
}

#[derive(Default)]
struct FolderSync {
    folder: Option<PathBuf>,
    device: String,
    written: Option<Snapshot>,
    seen: HashMap<String, i64>,
    status: Status,
}

impl Global for FolderSync {}

/// A name for this computer: its host name, and a few letters so two
/// computers with the same name don't share a file.
fn new_device() -> String {
    let host = std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_else(|_| "computer".into());
    let host: String = host.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
    format!("{}-{:04x}", host.trim_matches('-'), (nanos ^ std::process::id()) & 0xffff)
}

pub fn init(cx: &mut App) {
    let store = AppState::hub(cx).store().clone();
    let device = store.setting::<String>(DEVICE_KEY).unwrap_or_else(|| {
        let device = new_device();
        let _ = store.set_setting(DEVICE_KEY, &device);
        device
    });
    let folder = store.setting::<String>(FOLDER_KEY).map(PathBuf::from);
    let seen = store.setting(SEEN_KEY).unwrap_or_default();
    cx.set_global(FolderSync { folder, device, seen, ..Default::default() });
    if crate::demo::get(cx).is_some() {
        return;
    }
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(Duration::from_secs(20)).await;
            cx.update(run);
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

pub fn folder(cx: &App) -> Option<PathBuf> {
    cx.try_global::<FolderSync>()?.folder.clone()
}

pub fn status(cx: &App) -> Status {
    cx.try_global::<FolderSync>().map(|s| s.status.clone()).unwrap_or_default()
}

/// Sync through `folder` from now on (`None` stops), and sync at once.
pub fn set_folder(folder: Option<PathBuf>, cx: &mut App) {
    let store = AppState::hub(cx).store().clone();
    let saved = match &folder {
        Some(path) => store.set_setting(FOLDER_KEY, &path.to_string_lossy().to_string()),
        None => store.set_setting(FOLDER_KEY, &None::<String>),
    };
    if let Err(err) = saved {
        log::warn!("could not save the sync folder: {err}");
    }
    cx.update_global::<FolderSync, _>(|s, _| (s.folder, s.written, s.status) = (folder, None, Status::default()));
    run(cx);
    cx.refresh_windows();
}

fn write(path: &Path, snapshot: &Snapshot) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(snapshot).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path)
}

/// The other computers' files in `folder` newer than what was added.
fn others(folder: &Path, own: &str, seen: &HashMap<String, i64>) -> std::io::Result<(usize, Vec<(String, Snapshot)>)> {
    let (mut count, mut fresh) = (0, Vec::new());
    for entry in std::fs::read_dir(folder)? {
        let name = entry?.file_name().to_string_lossy().to_string();
        if !name.ends_with(SUFFIX) || name == own {
            continue;
        }
        count += 1;
        let Ok(text) = std::fs::read_to_string(folder.join(&name)) else { continue };
        match serde_json::from_str::<Snapshot>(&text) {
            Ok(snap) if seen.get(&name).is_none_or(|at| snap.at > *at) => fresh.push((name, snap)),
            Ok(_) => {}
            Err(err) => log::warn!("sync folder: {name} is not a sync file ({err})"),
        }
    }
    Ok((count, fresh))
}

/// Write this computer's file if it changed, then add the others'.
pub fn run(cx: &mut App) {
    let Some(state) = cx.try_global::<FolderSync>() else { return };
    let Some(folder) = state.folder.clone() else { return };
    if crate::demo::get(cx).is_some() {
        // The demo's folder is made up: nothing is written.
        return cx.update_global::<FolderSync, _>(|s, _| s.status.synced = Some(hn_cache::now()));
    }
    let own = format!("{}{SUFFIX}", state.device);
    let now = snapshot::take(&state.device, cx);
    let changed = state.written.as_ref() != Some(&now);
    let seen = state.seen.clone();
    cx.update_global::<FolderSync, _>(|s, _| s.written = Some(now.clone()));
    let io = cx.background_spawn(async move {
        if changed {
            write(&folder.join(&own), &Snapshot { at: hn_cache::now(), ..now })?;
        }
        others(&folder, &own, &seen)
    });
    cx.spawn(async move |cx| {
        let found = io.await;
        cx.update(|cx| finish(found, cx));
    })
    .detach();
}

fn finish(found: std::io::Result<(usize, Vec<(String, Snapshot)>)>, cx: &mut App) {
    let (others, fresh) = match found {
        Ok(found) => found,
        Err(err) => {
            log::warn!("sync folder: {err}");
            cx.update_global::<FolderSync, _>(|s, _| s.status.error = Some(err.to_string()));
            cx.refresh_windows();
            return;
        }
    };
    let added: usize = fresh.iter().map(|(_, snap)| snapshot::add(snap, cx)).sum();
    if added > 0 {
        log::info!("sync folder: added {added} things from {} files", fresh.len());
    }
    cx.update_global::<FolderSync, _>(|s, _| {
        s.seen.extend(fresh.iter().map(|(name, snap)| (name.clone(), snap.at)));
        s.status = Status { synced: Some(hn_cache::now()), others, added, error: None };
    });
    let (store, seen) = (AppState::hub(cx).store().clone(), cx.global::<FolderSync>().seen.clone());
    cx.background_spawn(async move {
        let _ = store.set_setting(SEEN_KEY, &seen);
    })
    .detach();
    cx.refresh_windows();
}

/// Demo mode: a folder that two other computers sync through.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(folder) = app.get("sync_folder").and_then(|v| v.as_str()) else { return };
    let status = Status { synced: Some(hn_cache::now() - 90), others: 2, added: 0, error: None };
    cx.update_global::<FolderSync, _>(|s, _| (s.folder, s.status) = (Some(PathBuf::from(folder)), status));
}

#[cfg(test)]
mod tests;
