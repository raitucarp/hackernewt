//! The RSS button on a feed of your own's page (see `state::feed_rss`):
//! "RSS file…" asks where to write it; once there, its menu writes it
//! again now, shows the folder, or stops keeping it up to date.

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Icon, Sizable as _, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Window, px};

use crate::state::custom_feeds::{self, Feed};
use crate::state::feed_rss;
use crate::theme::Palette;
use crate::ui::icons::AppIcon;

/// A file name from the feed's name, without characters file systems refuse.
fn file_name(name: &str) -> String {
    const BAD: &[char] = &['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
    format!("{}.xml", name.chars().map(|c| if BAD.contains(&c) { '-' } else { c }).collect::<String>().trim())
}

/// Write the feed now and say how it went.
fn write_now(feed: Feed, window: &mut Window, cx: &mut App) {
    let handle = window.window_handle();
    let name = feed.name.clone();
    feed_rss::write(feed, cx, move |result, cx| {
        let said = match result {
            Ok(n) => format!("Wrote {n} {} to the RSS file for {name}", crate::util::format::noun(n, "story", "stories")),
            Err(err) => format!("Could not write the RSS file: {err}"),
        };
        let _ = handle.update(cx, |_, window, cx| window.push_notification(said, cx));
    });
}

/// Ask where to keep `feed`'s RSS file, then write it there.
fn choose(feed: Feed, window: &mut Window, cx: &mut App) {
    let home = std::env::home_dir().unwrap_or_default();
    let dir = Some(home.join("Documents")).filter(|d| d.is_dir()).unwrap_or(home);
    let picked = cx.prompt_for_new_path(&dir, Some(&file_name(&feed.name)));
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(path))) = picked.await else { return };
        let path = path.to_string_lossy().into_owned();
        let _ = handle.update(cx, |_, window, cx| {
            custom_feeds::edit(&feed.id, cx, |f| f.rss = Some(path.clone()));
            write_now(Feed { rss: Some(path), ..feed }, window, cx);
        });
    })
    .detach();
}

pub(super) fn button(feed: &Feed, p: &Palette) -> AnyElement {
    let Some(path) = feed.rss.clone() else {
        let feed = feed.clone();
        return Button::new("my-feed-rss")
            .label("RSS file…")
            .icon(Icon::default().path(AppIcon::News.path()))
            .outline()
            .small()
            .rounded_full()
            .h(px(28.))
            .tooltip("Write this feed as an RSS file, kept up to date, for any feed reader")
            .on_click(move |_, window, cx| choose(feed.clone(), window, cx))
            .into_any_element();
    };
    let (feed, id) = (feed.clone(), feed.id.clone());
    Button::new("my-feed-rss")
        .label("RSS file")
        .icon(Icon::default().path(AppIcon::News.path()))
        .outline()
        .small()
        .rounded_full()
        .h(px(28.))
        .border_color(p.ember)
        .tooltip(format!("Kept up to date every 15 minutes: {path}"))
        .dropdown_menu(move |menu, _, _| {
            let (feed, id, folder) = (feed.clone(), id.clone(), std::path::Path::new(&path).parent().map(|d| d.to_string_lossy().into_owned()));
            menu.item(PopupMenuItem::new("Write it again now").on_click(move |_, window, cx| write_now(feed.clone(), window, cx)))
                .when_some(folder, |menu, folder| menu.item(PopupMenuItem::new("Show the folder").on_click(move |_, _, cx| cx.open_with_system(std::path::Path::new(&folder)))))
                .separator()
                .item(PopupMenuItem::new("Stop updating the file").on_click(move |_, window, cx| {
                    custom_feeds::edit(&id, cx, |f| f.rss = None);
                    window.push_notification("The RSS file stays where it is, but won't change any more", cx);
                }))
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_are_safe_files() {
        assert_eq!(super::file_name("Rust: GPUI?"), "Rust- GPUI-.xml");
    }
}
