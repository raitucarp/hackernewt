//! "Export" on the Saved page: asks where to write the collection on show
//! (or every collection), then writes Markdown, JSON when the file name
//! ends in `.json` or a spreadsheet when it ends in `.csv` (see
//! `collections::csv`), and says what it did.

use std::collections::HashMap;
use std::path::PathBuf;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Window};
use hn_api::{Item, ItemId};

use crate::state::AppState;
use crate::state::collections::{self, export};
use crate::util::time;

/// Where the save dialog starts: Documents, else the home folder.
fn start_dir() -> PathBuf {
    let home = std::env::home_dir().unwrap_or_default();
    Some(home.join("Documents")).filter(|d| d.is_dir()).unwrap_or(home)
}

/// A file name from a collection's name, without characters file systems refuse.
fn file_name(title: &str) -> String {
    const BAD: &[char] = &['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
    let clean: String = title.chars().map(|c| if BAD.contains(&c) { '-' } else { c }).collect();
    format!("{}.md", clean.trim())
}

/// Export collection `filter` (or all of them) through the save dialog.
pub fn export(filter: Option<String>, window: &mut Window, cx: &mut App) {
    let lib = collections::library(cx);
    let (title, chosen) = match filter.as_deref().and_then(|id| lib.get(id)) {
        Some(c) => (c.name.clone(), vec![c.clone()]),
        None => ("HackerNewt bookmarks".to_string(), lib.collections.clone()),
    };
    let (notes, tags) = (lib.notes.clone(), lib.tags.clone());
    let ids: Vec<ItemId> = chosen.iter().flat_map(|c| c.items.iter().map(|b| b.id)).collect();
    let picked = cx.prompt_for_new_path(&start_dir(), Some(&file_name(&title)));
    let (hub, handle) = (AppState::hub(cx).clone(), window.window_handle());
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(path))) = picked.await else { return };
        let known: HashMap<ItemId, Item> = hub.cached_items(ids).await.into_iter().map(|i| (i.id, i)).collect();
        let sections: Vec<export::Section> = chosen
            .iter()
            .map(|c| export::Section {
                name: c.name.clone(),
                items: c
                    .items
                    .iter()
                    .map(|b| export::Entry::of(b, known.get(&b.id)).noted(notes.get(&b.id).map(String::as_str)).tagged(tags.get(&b.id).map_or(&[], Vec::as_slice)))
                    .collect(),
            })
            .collect();
        let count: usize = sections.iter().map(|s| s.items.len()).sum();
        let ending = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let body = if ending == "json" {
            export::json(&sections)
        } else if ending == "csv" {
            collections::csv::write(&sections)
        } else {
            export::markdown(&title, &sections, &time::day(hn_cache::now()))
        };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let said = match std::fs::write(&path, body) {
            Ok(()) => format!("Exported {count} {} to {name}", crate::util::format::noun(count, "bookmark", "bookmarks")),
            Err(err) => {
                log::warn!("could not export to {}: {err}", path.display());
                format!("Could not write {name}: {err}")
            }
        };
        let _ = handle.update(cx, |_, window, cx| window.push_notification(said, cx));
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_safe_files() {
        assert_eq!(file_name("Saved"), "Saved.md");
        assert_eq!(file_name("Rust / GPUI: notes?"), "Rust - GPUI- notes-.md");
    }
}
