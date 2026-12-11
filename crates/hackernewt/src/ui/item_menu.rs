//! The right-click menu shared by every story, comment, job and profile.
//! A post's is short: Open thread, then Open ▸, Copy ▸, Save ▸, Explore ▸
//! and Follow & mute ▸ (see `item_groups`), then View as JSON. The
//! entries you used last come back at the top (see `menu_recent`). Copies
//! confirm with a small toast.

use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::{Icon, WindowExt as _};
use gpui_kit::{App, ClipboardItem, Context, Window};
use hn_api::{Item, User, endpoints};

use crate::state::{AppState, Route};
use std::rc::Rc;

use super::menu_recent::{self, Run};
use crate::ui::icons::AppIcon;
use crate::ui::json_view;
use crate::util::{browser, html};

pub(super) fn entry(label: &'static str, icon: AppIcon, run: impl Fn(&mut Window, &mut App) + 'static) -> PopupMenuItem {
    let run: Run = Rc::new(run);
    menu_recent::offer(label, icon, &run);
    shown(label, icon, run)
}

fn shown(label: &'static str, icon: AppIcon, run: Run) -> PopupMenuItem {
    PopupMenuItem::new(label).icon(Icon::default().path(icon.path())).on_click(move |_, window, cx| {
        menu_recent::used(label, cx);
        run(window, cx)
    })
}

/// Follow `name`, or stop; `author` words it for a post's menu.
pub(super) fn follow_entry(name: &str, followed: bool, author: bool) -> PopupMenuItem {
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

/// Menu for a story, comment, job or poll: Open thread, the entries used
/// last, the groups (see `item_groups`), then the raw JSON.
pub fn for_item(menu: PopupMenu, item: &Item, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    let id = item.id;
    let json = serde_json::to_string_pretty(item).unwrap_or_default();
    let recent = match menu_recent::on(cx) {
        true => menu_recent::pick(menu_recent::collect(|| drop(PopupMenu::build(window, cx, |m, w, cx| super::item_groups::add(m, item, w, cx)))), menu_recent::labels(cx)),
        false => Vec::new(),
    };
    let mut menu = menu.item(entry("Open thread", AppIcon::Thread, move |_, cx| AppState::go(Route::Item(id), cx))).separator();
    if !recent.is_empty() {
        menu = recent.into_iter().fold(menu.label("Recent"), |menu, (label, icon, run)| menu.item(shown(label, icon, run))).separator();
    }
    super::item_groups::add(menu, item, window, cx).separator().item(entry("View as JSON", AppIcon::Code, move |w, cx| json_view::open(format!("Item {id}"), json.clone(), w, cx)))
}

/// What "Read aloud" says for `item`: its title and text, if it has text.
pub(super) fn aloud(item: &Item) -> Option<String> {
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
pub(super) fn markdown_link(item: &Item) -> String {
    let escape = |text: &str| text.replace('\\', r"\\").replace('[', r"\[").replace(']', r"\]");
    let web = endpoints::item_web(item.id);
    match (item.title.as_deref().filter(|t| !t.is_empty()), item.url.as_deref()) {
        (Some(title), Some(url)) => format!("[{}]({url}) ([comments]({web}))", escape(title)),
        (Some(title), None) => format!("[{}]({web})", escape(title)),
        (None, _) => format!("[Comment by {}]({web})", escape(item.author())),
    }
}

/// `text` as a Markdown quote, credited to `author` with a link to `id`.
pub(super) fn quote(text: &str, author: &str, id: hn_api::ItemId) -> String {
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
