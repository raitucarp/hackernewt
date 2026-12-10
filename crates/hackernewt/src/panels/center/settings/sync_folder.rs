//! The Sync through a folder card under Data & sync: choose the folder,
//! sync now, stop, and how the last sync went.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, PathPromptOptions, div, px};

use super::controls::{card, heading, row};
use crate::state::folder_sync;
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

fn choose(cx: &mut App) {
    let picked = cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: Some("Sync here".into()) });
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(paths))) = picked.await else { return };
        if let Some(path) = paths.into_iter().next() {
            cx.update(|cx| folder_sync::set_folder(Some(path), cx));
        }
    })
    .detach();
}

fn said(status: &folder_sync::Status) -> String {
    if let Some(err) = &status.error {
        return format!("Couldn't use the folder: {err}");
    }
    let Some(at) = status.synced else { return "Not synced yet".to_string() };
    let others = match status.others {
        0 => "no other computer has synced here yet".to_string(),
        1 => "1 other computer".to_string(),
        n => format!("{n} other computers"),
    };
    let added = match status.added {
        0 => String::new(),
        n => format!(", {n} things added"),
    };
    format!("Synced {} · {others}{added}", crate::util::time::ago_phrase(at))
}

pub(super) fn section(p: &Palette, cx: &App) -> AnyElement {
    let folder = folder_sync::folder(cx);
    let what = "Each computer writes your saved posts and collections, notes, follows, saved searches, feeds and reading history to a file in a folder that Dropbox, Syncthing, iCloud Drive or a network share keeps in step, and adds what the others wrote. Removing something on one computer doesn't remove it on the others.";
    let rows = match folder {
        None => vec![row("Sync through a folder", what, pill("sync-choose", "Choose folder…", AppIcon::Folder, true, p).on_click(|_, _, cx| choose(cx)), p).into_any_element()],
        Some(path) => {
            let name = path.file_name().map_or_else(|| path.to_string_lossy().to_string(), |n| n.to_string_lossy().to_string());
            let hint = format!("{} · {}", path.display(), said(&folder_sync::status(cx)));
            let buttons = div()
                .flex()
                .gap(px(8.))
                .child(pill("sync-now", "Sync now", AppIcon::Sync, false, p).on_click(|_, _, cx| folder_sync::run(cx)))
                .child(pill("sync-change", "Change…", AppIcon::Folder, false, p).on_click(|_, _, cx| choose(cx)))
                .child(pill("sync-stop", "Stop", AppIcon::Close, false, p).on_click(|_, _, cx| folder_sync::set_folder(None, cx)));
            vec![row("Sync through a folder", what, div(), p).into_any_element(), row(name, hint, buttons, p).into_any_element()]
        }
    };
    div().child(heading("Sync through a folder", p)).child(card(rows, p)).into_any_element()
}
