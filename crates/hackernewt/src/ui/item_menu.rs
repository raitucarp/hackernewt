//! The right-click menu shared by every story, comment, job and profile:
//! copy text, id or links, open on Hacker News or the article, see more from
//! the same site, watch a story, mute or highlight it, save to a collection, and view the raw JSON the API returned. Copies confirm with a small toast.

use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::{Icon, WindowExt as _};
use gpui_kit::{App, ClipboardItem, Context, Window};
use hn_api::{Item, User, endpoints};

use crate::state::{AppState, Route};
use crate::ui::icons::AppIcon;
use crate::ui::json_view;
use crate::util::{browser, html};

fn entry(label: &'static str, icon: AppIcon, run: impl Fn(&mut Window, &mut App) + 'static) -> PopupMenuItem {
    PopupMenuItem::new(label).icon(Icon::default().path(icon.path())).on_click(move |_, window, cx| run(window, cx))
}

/// Follow `name`, or stop; `author` words it for a post's menu.
fn follow_entry(name: &str, followed: bool, author: bool) -> PopupMenuItem {
    let label = match (followed, author) {
        (false, false) => "Follow",
        (true, false) => "Stop following",
        (false, true) => "Follow author",
        (true, true) => "Stop following author",
    };
    let name = name.to_string();
    entry(label, if followed { AppIcon::UserCheck } else { AppIcon::UserPlus }, move |w, cx| {
        let said = crate::state::follows::toggle(&name, cx);
        w.push_notification(said, cx);
    })
}

/// Put `text` on the clipboard and say what was copied.
pub fn copy(text: String, what: &str, window: &mut Window, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    window.push_notification(format!("Copied {what}"), cx);
}

/// Menu for a story, comment, job or poll.
pub fn for_item(menu: PopupMenu, item: &Item, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    let id = item.id;
    let (text, title, url, author) = (item.text.clone(), item.title.clone(), item.url.clone(), item.author().to_string());
    let json = serde_json::to_string_pretty(item).unwrap_or_default();
    let mut menu = menu;
    if let Some(text) = text.filter(|t| !t.is_empty()) {
        let quoted = quote(&html::plain(&text), &author, id);
        menu = menu.item(entry("Copy text", AppIcon::Copy, move |w, cx| copy(html::plain(&text), "text", w, cx)));
        menu = menu.item(entry("Copy as quote", AppIcon::Quill, move |w, cx| copy(quoted.clone(), "quote", w, cx)));
        let it = item.clone();
        menu = menu.item(entry("Highlight a passage…", AppIcon::Highlight, move |w, cx| super::highlight_picker::for_item(&it, w, cx)));
    }
    if let Some(title) = title.filter(|t| !t.is_empty()) {
        menu = menu.item(entry("Copy title", AppIcon::Copy, move |w, cx| copy(title.clone(), "title", w, cx)));
    }
    menu = menu.item(entry("Copy ID", AppIcon::Copy, move |w, cx| copy(id.to_string(), &format!("ID {id}"), w, cx))).item(entry(
        "Copy Hacker News link",
        AppIcon::Link,
        move |w, cx| copy(endpoints::item_web(id), "link", w, cx),
    ));
    if let Some(url) = url.clone() {
        menu = menu.item(entry("Copy article link", AppIcon::Link, move |w, cx| copy(url.clone(), "article link", w, cx)));
    }
    let markdown = markdown_link(item);
    menu = menu.item(entry("Copy as Markdown link", AppIcon::Link, move |w, cx| copy(markdown.clone(), "Markdown link", w, cx)));
    if !item.kids.is_empty() {
        menu = menu.item(entry("Copy thread as Markdown", AppIcon::Thread, move |w, cx| super::thread_markdown::copy(id, w, cx)));
    }
    menu = super::thread_menu::add(menu.separator(), item, cx).item(entry("Open thread", AppIcon::Thread, move |_, cx| AppState::go(Route::Item(id), cx)));
    menu = menu.item(entry("Open in new window", AppIcon::NewWindow, move |_, cx| crate::panels::center::tabs::thread_window::open(id, cx))).item(entry(
        "Open on Hacker News",
        AppIcon::Globe,
        move |_, cx| browser::open(&endpoints::item_web(id), cx),
    ));
    if let Some(url) = url {
        menu = menu.item(entry("Open article", AppIcon::External, move |_, cx| browser::open(&url, cx)));
    }
    if let Some(spoken) = aloud(item) {
        let key = format!("item:{id}");
        menu = if crate::util::speech::speaking(&key, cx) {
            menu.item(entry("Stop reading aloud", AppIcon::Close, |_, cx| crate::util::speech::stop(cx)))
        } else {
            menu.item(entry("Read aloud", AppIcon::Volume, move |_, cx| crate::util::speech::speak(key.clone(), &spoken, cx)))
        };
    }
    if item.title.is_some() {
        let (queued, story) = (crate::state::read_later::queued(id, cx), item.clone());
        let label = if queued { "Remove from Read later" } else { "Read later" };
        menu = menu.item(entry(label, AppIcon::Later, move |w, cx| {
            let said = crate::state::read_later::toggle(&story, cx);
            w.push_notification(said, cx);
        }));
    }
    if item.title.is_some() && !item.is_comment() {
        let story = item.clone();
        let label = if crate::state::pinned::is_pinned(id, cx) {
            "Unpin from the left panel"
        } else {
            "Pin to the left panel"
        };
        menu = menu.item(entry(label, AppIcon::Pin, move |w, cx| {
            let said = crate::state::pinned::toggle(&story, cx);
            w.push_notification(said, cx);
        }));
    }
    if crate::state::watching::can_watch(item) {
        let (on, story) = (crate::state::watching::watching(id, cx), item.clone());
        let (label, icon) = if on { ("Stop watching", AppIcon::EyeOn) } else { ("Watch for new comments", AppIcon::Eye) };
        menu = menu.item(entry(label, icon, move |w, cx| {
            let said = crate::state::watching::toggle(&story, cx);
            w.push_notification(said, cx);
        }));
    }
    let followed = crate::state::follows::follows(&author, cx);
    let follow = follow_entry(&author, followed, true);
    let mut menu = menu.item(entry("View author", AppIcon::User, move |_, cx| AppState::go(Route::User(author.clone()), cx))).item(follow);
    if let Some(domain) = item.domain() {
        menu = menu.item(entry("More from this site", AppIcon::Globe, move |_, cx| AppState::go(Route::Domain(domain.clone()), cx)));
    }
    super::save_menu::add(super::filter_menu::add(menu, item, cx), item, window, cx)
        .separator()
        .item(entry("View as JSON", AppIcon::Code, move |w, cx| json_view::open(format!("Item {id}"), json.clone(), w, cx)))
}

/// What "Read aloud" says for `item`: its title and text, if it has text.
fn aloud(item: &Item) -> Option<String> {
    let text = html::plain(item.text.as_deref().filter(|t| !t.is_empty())?);
    Some(match item.title.as_deref().filter(|t| !t.is_empty()) {
        Some(title) => format!(
            "{title}.

{text}"
        ),
        None => format!("{} wrote: {text}", item.author()),
    })
}

/// `item` as a Markdown link: a story's title to its article, with its
/// comments after; anything else to its Hacker News page.
fn markdown_link(item: &Item) -> String {
    let escape = |text: &str| text.replace('\\', r"\\").replace('[', r"\[").replace(']', r"\]");
    let web = endpoints::item_web(item.id);
    match (item.title.as_deref().filter(|t| !t.is_empty()), item.url.as_deref()) {
        (Some(title), Some(url)) => format!("[{}]({url}) ([comments]({web}))", escape(title)),
        (Some(title), None) => format!("[{}]({web})", escape(title)),
        (None, _) => format!("[Comment by {}]({web})", escape(item.author())),
    }
}

/// `text` as a Markdown quote, credited to `author` with a link to `id`.
fn quote(text: &str, author: &str, id: hn_api::ItemId) -> String {
    let lines: Vec<String> = text.lines().map(|l| if l.trim().is_empty() { ">".to_string() } else { format!("> {l}") }).collect();
    format!("{}\n>\n> — {author}, [on Hacker News]({})", lines.join("\n"), endpoints::item_web(id))
}

/// Menu for a profile.
pub fn for_user(menu: PopupMenu, name: &str, user: Option<&User>, followed: bool) -> PopupMenu {
    let (copy_name, web_name, open_name) = (name.to_string(), name.to_string(), name.to_string());
    let note_name = name.to_string();
    let menu = menu
        .item(follow_entry(name, followed, false))
        .item(entry("Your note on them…", AppIcon::Tag, move |w, cx| crate::state::person_notes::edit(&note_name, w, cx)))
        .separator();
    let json = user.and_then(|u| serde_json::to_string_pretty(u).ok());
    let menu = menu
        .item(entry("Copy username", AppIcon::Copy, move |w, cx| copy(copy_name.clone(), "username", w, cx)))
        .item(entry("Copy profile link", AppIcon::Link, move |w, cx| copy(endpoints::user_web(&web_name), "link", w, cx)))
        .separator()
        .item(entry("Open on Hacker News", AppIcon::Globe, move |_, cx| browser::open(&endpoints::user_web(&open_name), cx)));
    match json {
        Some(json) => {
            let title = format!("User {name}");
            menu.separator().item(entry("View as JSON", AppIcon::Code, move |w, cx| json_view::open(title.clone(), json.clone(), w, cx)))
        }
        None => menu,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_links_name_the_post() {
        let mut story: Item =
            serde_json::from_str(r#"{"id": 8863, "type": "story", "by": "dhouston", "title": "My YC app: Dropbox [beta]", "url": "http://dropbox.com"}"#).unwrap();
        let web = endpoints::item_web(8863);
        assert_eq!(markdown_link(&story), format!(r"[My YC app: Dropbox \[beta\]](http://dropbox.com) ([comments]({web}))"));
        story.url = None;
        assert_eq!(markdown_link(&story), format!(r"[My YC app: Dropbox \[beta\]]({web})"));
        let comment: Item = serde_json::from_str(r#"{"id": 8863, "type": "comment", "by": "pg", "parent": 1, "text": "Hi"}"#).unwrap();
        assert_eq!(markdown_link(&comment), format!("[Comment by pg]({web})"));
        assert_eq!(quote("One\n\nTwo", "pg", 8863), format!("> One\n>\n> Two\n>\n> — pg, [on Hacker News]({web})"));
    }
}
