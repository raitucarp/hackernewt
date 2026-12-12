//! The e-reader folder: a folder that e-books go to directly, with no
//! Save dialog, so Calibre, a synced Kindle or Kobo folder or a reader
//! app picks them up. Unset, each e-book asks where to go. Kept in the
//! cache's settings. `write` is where every EPUB HackerNewt makes is saved.

use std::path::{Path, PathBuf};

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Global, Window};

use super::AppState;

const KEY: &str = "ebook_folder";

struct Folder(Option<PathBuf>);

impl Global for Folder {}

pub fn init(cx: &mut App) {
    let path: Option<PathBuf> = AppState::hub(cx).store().setting(KEY).unwrap_or(None);
    cx.set_global(Folder(path));
}

/// The folder, when one is set.
pub fn get(cx: &App) -> Option<PathBuf> {
    cx.try_global::<Folder>().and_then(|f| f.0.clone())
}

pub fn set(path: Option<PathBuf>, cx: &mut App) {
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &path)
    {
        log::warn!("could not save the e-book folder: {err}");
    }
    cx.set_global(Folder(path));
    cx.refresh_windows();
}

/// Demo mode: `"ebook_folder": "C:\Books"`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    if let Some(path) = app.get("ebook_folder").and_then(|v| v.as_str()) {
        cx.set_global(Folder(Some(path.into())));
    }
}

/// `title` as a file name: no characters Windows refuses, at most 80.
pub fn file_name(title: &str) -> String {
    let name: String = title.chars().map(|c| if r#"\/:*?"<>|"#.contains(c) { '-' } else { c }).take(80).collect();
    format!("{}.epub", name.trim().trim_end_matches('.'))
}

/// The folder's name, for the toast.
fn short(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}

/// Save `bytes` as `title`'s e-book: straight into the e-reader folder,
/// or where the Save dialog says. `said` words the toast from the file's
/// name and where it went.
pub fn write(title: &str, bytes: Vec<u8>, said: impl FnOnce(&str, &str) -> String + 'static, window: &mut Window, cx: &mut App) {
    let name = file_name(title);
    let handle = window.window_handle();
    if let Some(folder) = get(cx) {
        let path = folder.join(&name);
        let place = format!("your e-book folder, {}", short(&folder));
        let text = match std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&path, bytes)) {
            Ok(()) => said(&name, &place),
            Err(err) => format!("Could not write {name} to {place}: {err}"),
        };
        window.push_notification(text, cx);
        return;
    }
    let home = std::env::home_dir().unwrap_or_default();
    let dir: PathBuf = Some(home.join("Documents")).filter(|d| d.is_dir()).unwrap_or(home);
    let picked = cx.prompt_for_new_path(&dir, Some(&name));
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(path))) = picked.await else { return };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let place = path.parent().map(short).unwrap_or_default();
        let text = match std::fs::write(&path, bytes) {
            Ok(()) => said(&name, &place),
            Err(err) => format!("Could not write {name}: {err}"),
        };
        let _ = handle.update(cx, |_, window, cx| window.push_notification(text, cx));
    })
    .detach();
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_files_safely() {
        assert_eq!(super::file_name("Show HN: a/b?"), "Show HN- a-b-.epub");
        assert_eq!(super::file_name("Read later"), "Read later.epub");
        assert_eq!(super::file_name("Ends with dots..."), "Ends with dots.epub");
    }
}
