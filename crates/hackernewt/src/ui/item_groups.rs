//! The right-click menu's groups, each a submenu so the menu stays a few
//! lines long: Open, Copy, Save (with Save to ▸ inside it), Explore and
//! Follow & mute. A group with nothing to offer for a post is left out.

use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::{Icon, WindowExt as _};
use gpui_kit::{Context, Window};
use hn_api::{Item, endpoints};

use super::item_menu::{aloud, copy, entry, follow_entry, markdown_link, quote};
use crate::state::{AppState, Route};
use crate::ui::icons::AppIcon;
use crate::util::{browser, html};

type Fill = fn(PopupMenu, &Item, &mut Window, &mut Context<PopupMenu>) -> PopupMenu;

fn group(menu: PopupMenu, icon: AppIcon, label: &'static str, item: &Item, fill: Fill, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    let item = item.clone();
    menu.submenu_with_icon(Some(Icon::default().path(icon.path())), label, window, cx, move |menu, window, cx| fill(menu, &item, window, cx))
}

/// The five groups, after "Open thread".
pub fn add(menu: PopupMenu, item: &Item, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    let menu = group(menu, AppIcon::External, "Open", item, open, window, cx);
    let menu = group(menu, AppIcon::Copy, "Copy", item, copying, window, cx);
    let menu = group(menu, AppIcon::Bookmark, "Save", item, save, window, cx);
    let explores = !item.kids.is_empty() || aloud(item).is_some() || crate::state::watching::can_watch(item) || super::back_and_forth::other(item, cx).is_some();
    let menu = if explores { group(menu, AppIcon::Chart, "Explore", item, explore, window, cx) } else { menu };
    group(menu, AppIcon::Users, "Follow & mute", item, follow, window, cx)
}

/// Open ▸: elsewhere, and the people and sites around the post.
fn open(menu: PopupMenu, item: &Item, _: &mut Window, _: &mut Context<PopupMenu>) -> PopupMenu {
    let (id, author) = (item.id, item.author().to_string());
    let mut menu = menu.item(entry("Open in new window", AppIcon::NewWindow, move |_, cx| crate::panels::center::tabs::thread_window::open(id, cx))).item(entry(
        "Open on Hacker News",
        AppIcon::Globe,
        move |_, cx| browser::open(&endpoints::item_web(id), cx),
    ));
    if let Some(url) = item.url.clone() {
        menu = menu.item(entry("Open article", AppIcon::External, move |_, cx| browser::open(&url, cx)));
    }
    menu = menu.separator().item(entry("View author", AppIcon::User, move |_, cx| AppState::go(Route::User(author.clone()), cx)));
    match item.domain() {
        Some(domain) => menu.item(entry("More from this site", AppIcon::Globe, move |_, cx| AppState::go(Route::Domain(domain.clone()), cx))),
        None => menu,
    }
}

/// Copy ▸: the text, the links, and the whole thread.
fn copying(menu: PopupMenu, item: &Item, _: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    let (id, mut menu) = (item.id, menu);
    if let Some(text) = item.text.clone().filter(|t| !t.is_empty()) {
        let quoted = quote(&html::plain(&text), item.author(), id);
        menu = menu.item(entry("Copy text", AppIcon::Copy, move |w, cx| copy(html::plain(&text), "text", w, cx)));
        menu = menu.item(entry("Copy as quote", AppIcon::Quill, move |w, cx| copy(quoted.clone(), "quote", w, cx)));
    }
    if let Some(title) = item.title.clone().filter(|t| !t.is_empty()) {
        menu = menu.item(entry("Copy title", AppIcon::Copy, move |w, cx| copy(title.clone(), "title", w, cx)));
    }
    menu = menu.item(entry("Copy ID", AppIcon::Copy, move |w, cx| copy(id.to_string(), &format!("ID {id}"), w, cx))).separator();
    menu = menu.item(entry("Copy Hacker News link", AppIcon::Link, move |w, cx| copy(endpoints::item_web(id), "link", w, cx)));
    if let Some(url) = item.url.clone() {
        menu = menu.item(entry("Copy article link", AppIcon::Link, move |w, cx| copy(url.clone(), "article link", w, cx)));
    }
    let markdown = markdown_link(item);
    menu = menu.item(entry("Copy as Markdown link", AppIcon::Link, move |w, cx| copy(markdown.clone(), "Markdown link", w, cx)));
    // Your own formats (Settings → Browser). Named by you, so not in Recent.
    // Each with its Ctrl+Shift+number keys on the right.
    for (n, format) in crate::state::copy_formats::all(cx).into_iter().enumerate().filter(|_| item.title.is_some()) {
        menu = menu.item(super::copy_key_entry::entry(n, format.name.clone(), crate::state::copy_formats::fill(&format.line, item)));
    }
    match item.kids.is_empty() {
        true => menu,
        false => menu.separator().item(entry("Copy thread as Markdown", AppIcon::Thread, move |w, cx| super::thread_markdown::copy(id, w, cx))),
    }
}

/// Save ▸: Read later (and Read by ▸ once queued), Save to ▸, tags and
/// notes, a passage, the page, a pin.
fn save(menu: PopupMenu, item: &Item, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    let (id, mut menu) = (item.id, menu);
    if item.title.is_some() {
        let (queued, story) = (crate::state::read_later::queued(id, cx), item.clone());
        menu = menu.item(entry(if queued { "Remove from Read later" } else { "Read later" }, AppIcon::Later, move |w, cx| {
            let said = crate::state::read_later::toggle(&story, cx);
            w.push_notification(said, cx);
        }));
        if queued {
            menu = read_by(menu, id, window, cx);
        }
    }
    menu = super::save_menu::add(menu, item, window, cx).separator();
    if item.text.as_deref().is_some_and(|t| !t.is_empty()) {
        let it = item.clone();
        menu = menu.item(entry("Highlight a passage…", AppIcon::Highlight, move |w, cx| super::highlight_picker::for_item(&it, w, cx)));
    }
    if item.parent.is_none() || !item.kids.is_empty() {
        let title = item.title.clone().filter(|_| item.parent.is_none());
        menu = menu.submenu_with_icon(Some(Icon::default().path(AppIcon::Download.path())), "Save thread", window, cx, move |menu, _, _| {
            let menu = menu.item(entry("Save as a web page…", AppIcon::Link, move |w, cx| super::thread_html::save(id, false, w, cx)));
            let menu = menu.item(entry("Save as a PDF…", AppIcon::Download, move |w, cx| super::thread_html::save(id, true, w, cx)));
            match title.clone() {
                Some(title) => menu.item(entry("Save as an e-book…", AppIcon::News, move |w, cx| super::saved_epub::save(title.clone(), vec![id], w, cx))),
                None => menu,
            }
        });
    }
    if item.title.is_some() && !item.is_comment() {
        let (pinned, story) = (crate::state::pinned::is_pinned(id, cx), item.clone());
        menu = menu.item(entry(if pinned { "Unpin from the left panel" } else { "Pin to the left panel" }, AppIcon::Pin, move |w, cx| {
            let said = crate::state::pinned::toggle(&story, cx);
            w.push_notification(said, cx);
        }));
    }
    menu
}

/// Read by ▸: today, tomorrow, Friday, in a week; No date once one is set.
fn read_by(menu: PopupMenu, id: hn_api::ItemId, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    use crate::state::read_by;
    let set = read_by::get(id, cx).is_some();
    menu.submenu_with_icon(Some(Icon::default().path(AppIcon::Bell.path())), "Read by", window, cx, move |menu, _, _| {
        let now = jiff::ZonedDateTime::now();
        let menu = read_by::choices(&now).into_iter().fold(menu, |menu, (label, by)| {
            let said = read_by::label(by, &now).0;
            menu.item(PopupMenuItem::new(label).on_click(move |_, w, cx| {
                read_by::set(id, Some(by), cx);
                w.push_notification(said.clone(), cx);
            }))
        });
        if !set {
            return menu;
        }
        menu.separator().item(PopupMenuItem::new("No date").on_click(move |_, _, cx| read_by::set(id, None, cx)))
    })
}

/// Explore ▸: the thread at a glance, its links, a back-and-forth, reading
/// aloud and watching for new comments.
fn explore(menu: PopupMenu, item: &Item, _: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    let (id, mut menu) = (item.id, super::thread_menu::add(menu, item, cx));
    if let Some(spoken) = aloud(item) {
        let key = format!("item:{id}");
        menu = match crate::util::speech::speaking(&key, cx) {
            true => menu.item(entry("Stop reading aloud", AppIcon::Close, |_, cx| crate::util::speech::stop(cx))),
            false => menu.item(entry("Read aloud", AppIcon::Volume, move |_, cx| crate::util::speech::speak(key.clone(), &spoken, cx))),
        };
    }
    if crate::state::watching::can_watch(item) {
        let (on, story) = (crate::state::watching::watching(id, cx), item.clone());
        let (label, icon) = if on { ("Stop watching", AppIcon::EyeOn) } else { ("Watch for new comments", AppIcon::Eye) };
        menu = menu.item(entry(label, icon, move |w, cx| {
            let said = crate::state::watching::toggle(&story, cx);
            w.push_notification(said, cx);
        }));
    }
    menu
}

/// Follow & mute ▸: the author, then muting, highlighting and snoozing.
fn follow(menu: PopupMenu, item: &Item, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    let author = item.author().to_string();
    let menu = menu.item(follow_entry(&author, crate::state::follows::follows(&author, cx), true));
    super::filter_menu::add(menu, item, window, cx)
}
