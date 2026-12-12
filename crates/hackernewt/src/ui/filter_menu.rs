//! The Mute and Highlight entries of a post's right-click menu: mute or
//! highlight a story's site, mute its author, for good or for a week
//! (Mute for a week ▸), snooze its author until a time (Snooze @name ▸, see
//! `snooze_person`), and snooze the story itself (Snooze ▸); on a
//! comment, mute the conversation it starts (see `state::muted_chains`).
//! A story with replies can also fold a word in just its thread (see
//! `state::fold_here`).
//! Each confirms with a toast; a snooze offers Undo.

use gpui_kit::component::Icon;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::{App, Context, Window};
use hn_api::Item;

use crate::state::filters::{self, Kind, Which, expiry};
use crate::state::snooze;
use crate::ui::icons::AppIcon;

fn entry(label: String, icon: AppIcon, which: Which, kind: Kind, value: String) -> PopupMenuItem {
    PopupMenuItem::new(label).icon(Icon::default().path(icon.path())).on_click(move |_, window, cx| {
        if let Some(said) = filters::add(which, kind, &value, cx) {
            window.push_notification(said, cx);
        }
    })
}

/// What a story's mutes act on: its site and its author.
fn targets(item: &Item) -> Vec<(Kind, String, String)> {
    let mut out = Vec::new();
    if let Some(site) = item.domain() {
        out.push((Kind::Site, site.to_string(), site.to_string()));
    }
    let author = item.author().to_string();
    if !author.is_empty() {
        out.push((Kind::Person, format!("@{author}"), author));
    }
    out
}

/// Add the entries for a story, or a comment's mute-the-conversation.
pub fn add(menu: PopupMenu, item: &Item, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    if item.is_comment() {
        let id = item.id;
        let label = if crate::state::muted_chains::is_muted(id, cx) {
            "Unmute this conversation"
        } else {
            "Mute this conversation"
        };
        return menu.separator().item(PopupMenuItem::new(label).icon(Icon::default().path(AppIcon::Shield.path())).on_click(move |_, window, cx| {
            let said = crate::state::muted_chains::toggle(id, cx);
            window.push_notification(said, cx);
        }));
    }
    if item.title.is_none() {
        return menu;
    }
    let mut menu = menu.separator();
    let targets = targets(item);
    for (kind, shown, value) in &targets {
        menu = menu.item(entry(format!("Mute {shown}"), AppIcon::Shield, Which::Mute, *kind, value.clone()));
        if *kind == Kind::Site {
            menu = menu.item(entry(format!("Highlight {shown}"), AppIcon::Sparkles, Which::Highlight, *kind, value.clone()));
        }
    }
    if !item.kids.is_empty() {
        let story = item.id;
        menu = menu.item(PopupMenuItem::new("Fold a word in this thread…").icon(Icon::default().path(AppIcon::Funnel.path())).on_click(move |_, window, cx| {
            let fold = move |word: String, window: &mut Window, cx: &mut App| {
                if let Some(said) = crate::state::fold_here::add(story, &word, cx) {
                    window.push_notification(said, cx);
                }
            };
            crate::ui::name_prompt::ask("Fold a word in this thread", "", "A word, like crypto", "Fold", fold, window, cx);
        }));
    }
    if !targets.is_empty() {
        menu = menu.submenu_with_icon(Some(Icon::default().path(AppIcon::Clock.path())), "Mute for a week", window, cx, move |menu, _, _| {
            targets.iter().fold(menu, |menu, (kind, shown, value)| {
                let (kind, value) = (*kind, value.clone());
                menu.item(PopupMenuItem::new(shown.clone()).on_click(move |_, window, cx| {
                    if let Some(said) = expiry::add_for(kind, &value, expiry::WEEK, "for a week", cx) {
                        window.push_notification(said, cx);
                    }
                }))
            })
        });
    }
    let menu = crate::ui::snooze_person::add(menu, item.author(), window, cx);
    snoozing(menu.separator(), item, window, cx)
}

/// Snooze ▸ (a day, 3 days, a week, then this evening, the weekend or
/// Monday morning while they're ahead), or Wake this story for one snoozed.
fn snoozing(menu: PopupMenu, item: &Item, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    let id = item.id;
    if snooze::sleeping(id, cx) {
        return menu.item(PopupMenuItem::new("Wake this story").icon(Icon::default().path(AppIcon::Bell.path())).on_click(move |_, window, cx| {
            snooze::wake(id, cx);
            window.push_notification("It's back in your feeds", cx);
        }));
    }
    let story = item.clone();
    menu.submenu_with_icon(Some(Icon::default().path(AppIcon::Later.path())), "Snooze", window, cx, move |menu, _, _| {
        let menu = snooze::SPANS.iter().fold(menu, |menu, (days, label)| {
            let (days, story) = (*days, story.clone());
            menu.item(PopupMenuItem::new(*label).on_click(move |_, window, cx: &mut App| {
                let said = snooze::snooze(&story, days, cx);
                crate::ui::undo::offer(said, move |_, cx| snooze::wake(id, cx), window, cx);
            }))
        });
        snooze::when::choices(&jiff::ZonedDateTime::now()).into_iter().fold(menu.separator(), |menu, (when, at)| {
            let story = story.clone();
            menu.item(PopupMenuItem::new(when.label()).on_click(move |_, window, cx: &mut App| {
                let said = snooze::until(&story, at, when.phrase(), cx);
                crate::ui::undo::offer(said, move |_, cx| snooze::wake(id, cx), window, cx);
            }))
        })
    })
}
