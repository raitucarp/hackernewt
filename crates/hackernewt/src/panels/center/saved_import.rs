//! "Import" on the Saved page: pick a file, then add the bookmarks in it
//! (see `collections::import`) and say how many were new.

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, PathPromptOptions, Window};

use crate::state::collections::{self, import};
use crate::util::format;

/// What an import of `added` new bookmarks out of `listed` says.
fn said(added: usize, listed: usize, name: &str) -> String {
    match (listed, added) {
        (0, _) => format!("No Hacker News posts found in {name}"),
        (_, 0) => format!("Everything in {name} is already saved"),
        _ => format!("Imported {added} {} from {name}", format::noun(added, "bookmark", "bookmarks")),
    }
}

pub fn import(window: &mut Window, cx: &mut App) {
    let picked = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: Some("Import".into()) });
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(paths))) = picked.await else { return };
        let Some(path) = paths.into_iter().next() else { return };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let message = match std::fs::read_to_string(&path) {
            Ok(text) => {
                let found = import::read(&text, hn_cache::now());
                let listed: usize = found.sections.iter().map(|s| s.1.len()).sum();
                let added = cx.update(|cx| collections::update(cx, |lib| lib.import(found)));
                said(added, listed, &name)
            }
            Err(err) => format!("Could not read {name}: {err}"),
        };
        let _ = handle.update(cx, |_, window, cx| window.push_notification(message, cx));
    })
    .detach();
}

#[cfg(test)]
mod tests {
    #[test]
    fn says_what_it_found() {
        assert_eq!(super::said(0, 0, "a.md"), "No Hacker News posts found in a.md");
        assert_eq!(super::said(0, 3, "a.md"), "Everything in a.md is already saved");
        assert_eq!(super::said(1, 3, "a.md"), "Imported 1 bookmark from a.md");
    }
}
