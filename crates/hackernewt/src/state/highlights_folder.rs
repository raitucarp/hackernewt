//! Highlights kept in a folder as Markdown, for a notes app such as
//! Obsidian: one file per story, named after it, with each passage as a
//! quote, who wrote it with a link, your note and its tags as `#tag`; and
//! one file per tag under `Tags/` (see `tags`). Written when you choose
//! the folder and whenever a highlight is added, changed or removed. A list
//! of the files written (`.hackernewt-highlights.json`) lets a story's file
//! go once its last highlight does, and keeps every other file safe.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use gpui_kit::{App, AppContext as _, Global};

use super::AppState;
use super::highlights::{self, Highlight};

const KEY: &str = "highlights_folder";
const LIST: &str = ".hackernewt-highlights.json";

struct Folder(Option<String>);

impl Global for Folder {}

pub fn init(cx: &mut App) {
    let folder: Option<String> = AppState::hub(cx).store().setting(KEY);
    cx.set_global(Folder(folder));
}

/// The folder highlights are kept in, if any.
pub fn get(cx: &App) -> Option<String> {
    cx.try_global::<Folder>().and_then(|f| f.0.clone())
}

/// Keep highlights in `folder` from now on (written at once), or stop.
pub fn set(folder: Option<String>, cx: &mut App, done: impl FnOnce(Result<usize, String>, &mut App) + 'static) {
    cx.set_global(Folder(folder.clone()));
    cx.refresh_windows();
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &folder)
    {
        log::warn!("could not save the highlights folder: {err}");
    }
    if folder.is_some() {
        write(cx, done);
    }
}

/// Highlights changed: bring the folder up to date, if there is one.
pub fn changed(cx: &mut App) {
    if get(cx).is_some() {
        write(cx, |result, _| {
            if let Err(err) = result {
                log::warn!("could not write highlights to their folder: {err}");
            }
        });
    }
}

/// Write every story's file now; `done` hears how many files were written.
/// The demo never writes.
pub fn write(cx: &mut App, done: impl FnOnce(Result<usize, String>, &mut App) + 'static) {
    let Some(folder) = get(cx).map(PathBuf::from) else { return };
    let files = files(highlights::list(cx));
    if crate::demo::get(cx).is_some() {
        return done(Ok(files.len()), cx);
    }
    let task = cx.background_spawn(async move { write_all(&folder, &files).map_err(|e| e.to_string()) });
    cx.spawn(async move |cx| {
        let result = task.await;
        cx.update(|cx| done(result, cx));
    })
    .detach();
}

/// `title` as a file name: characters file systems refuse become dashes.
pub(super) fn file_name(title: &str) -> String {
    const BAD: &[char] = &['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
    let name: String = title.chars().map(|c| if BAD.contains(&c) || c.is_control() { '-' } else { c }).take(100).collect();
    let name = name.trim().trim_end_matches('.');
    format!("{}.md", if name.is_empty() { "Untitled" } else { name })
}

/// One Markdown file per story: its name and text, passages oldest
/// first; then the tags' files.
pub fn files(list: &[Highlight]) -> Vec<(String, String)> {
    let mut out = stories(list);
    out.extend(tags::files(list));
    out
}

fn stories(list: &[Highlight]) -> Vec<(String, String)> {
    let mut stories: BTreeMap<String, Vec<&Highlight>> = BTreeMap::new();
    for h in list.iter().rev() {
        stories.entry(file_name(&h.title)).or_default().push(h);
    }
    stories
        .into_iter()
        .map(|(name, kept)| {
            let mut text = format!("# {}\n", kept[0].title);
            for h in kept {
                let quote: Vec<String> = h.quote.lines().map(|l| format!("> {l}")).collect();
                let from = if h.article { format!("from the article ({})", h.by) } else { h.by.clone() };
                let link = hn_api::endpoints::item_web(h.item);
                text.push_str(&format!("\n{}\n\n— {from} · [on Hacker News]({link}) · {}\n", quote.join("\n"), crate::util::time::day(h.added)));
                if !h.note.is_empty() {
                    text.push_str(&format!("\n{}\n", h.note));
                }
                if !h.tags.is_empty() {
                    text.push_str(&format!("\n{}\n", h.tags.iter().map(|t| format!("#{t}")).collect::<Vec<_>>().join(" ")));
                }
            }
            (name, text)
        })
        .collect()
}

/// Write `files` into `dir`, and delete the ones written last time that
/// are gone now (only those). Returns how many were written.
fn write_all(dir: &Path, files: &[(String, String)]) -> std::io::Result<usize> {
    std::fs::create_dir_all(dir.join(tags::DIR))?;
    let old: Vec<String> = std::fs::read(dir.join(LIST)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    for (name, text) in files {
        if std::fs::read_to_string(dir.join(name)).ok().as_deref() != Some(text.as_str()) {
            std::fs::write(dir.join(name), text)?;
        }
    }
    let names: Vec<String> = files.iter().map(|(n, _)| n.clone()).collect();
    for gone in old.iter().filter(|n| !names.contains(n) && tags::ours(n)) {
        let _ = std::fs::remove_file(dir.join(gone));
    }
    std::fs::write(dir.join(LIST), serde_json::to_vec_pretty(&names).map_err(std::io::Error::other)?)?;
    Ok(files.len())
}

mod tags;
#[cfg(test)]
mod tests;
