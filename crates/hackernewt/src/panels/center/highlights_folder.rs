//! The Highlights page's folder button (see `state::highlights_folder`):
//! "Keep in a folder…" asks for one; once chosen, its menu writes the
//! files again, shows the folder, or stops keeping them there.

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Icon, Sizable as _, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, PathPromptOptions, Window, px};

use crate::state::highlights_folder;
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::util::format::noun;

/// Say how writing went, in `window`.
fn report(window: &Window) -> impl FnOnce(Result<usize, String>, &mut App) + 'static {
    let handle = window.window_handle();
    move |result, cx| {
        let said = match result {
            Ok(n) => format!("Wrote {n} {} of highlights", noun(n, "file", "files")),
            Err(err) => format!("Could not write your highlights: {err}"),
        };
        let _ = handle.update(cx, |_, window, cx| window.push_notification(said, cx));
    }
}

fn choose(window: &mut Window, cx: &mut App) {
    let picked = cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: Some("Keep here".into()) });
    let done = report(window);
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(paths))) = picked.await else { return };
        if let Some(path) = paths.into_iter().next() {
            cx.update(|cx| highlights_folder::set(Some(path.to_string_lossy().into_owned()), cx, done));
        }
    })
    .detach();
}

pub(super) fn button(p: &Palette, cx: &App) -> AnyElement {
    let Some(folder) = highlights_folder::get(cx) else {
        return Button::new("highlights-folder")
            .label("Keep in a folder…")
            .icon(Icon::default().path(AppIcon::Folder.path()))
            .outline()
            .small()
            .rounded_full()
            .h(px(28.))
            .tooltip("Write your highlights as Markdown files, one per story, for Obsidian or any notes app")
            .on_click(|_, window, cx| choose(window, cx))
            .into_any_element();
    };
    Button::new("highlights-folder")
        .label("In a folder")
        .icon(Icon::default().path(AppIcon::Folder.path()))
        .outline()
        .small()
        .rounded_full()
        .h(px(28.))
        .border_color(p.ember)
        .tooltip(format!("Kept up to date as Markdown files: {folder}"))
        .dropdown_menu(move |menu, _, _| {
            let folder = folder.clone();
            menu.item(PopupMenuItem::new("Write them again now").on_click(|_, window, cx| highlights_folder::write(cx, report(window))))
                .item(PopupMenuItem::new("Show the folder").on_click(move |_, _, cx| cx.open_with_system(std::path::Path::new(&folder))))
                .separator()
                .item(PopupMenuItem::new("Stop keeping them there").on_click(|_, window, cx| {
                    highlights_folder::set(None, cx, |_, _| {});
                    window.push_notification("Highlights are no longer written to the folder. Its files stay", cx);
                }))
        })
        .into_any_element()
}
