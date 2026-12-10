//! The desktop cards: Tray and window under Account, and the global
//! hotkey at the top of Shortcuts (see `crate::desktop`).

use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div, px};

use super::controls::{card, heading, row, switch};
use crate::desktop::{self, CHOICES, HAS_TRAY};
use crate::theme::Palette;

pub(super) fn tray_section(p: &Palette, cx: &App) -> AnyElement {
    let now = desktop::get(cx);
    let (tray, keep) = (now.tray, now.keep_running);
    let mut rows = Vec::new();
    if HAS_TRAY {
        rows.push(
            row(
                if cfg!(target_os = "macos") { "Menu bar icon" } else { "Tray icon" },
                if cfg!(target_os = "linux") {
                    "Shows how many replies are unread and how many new posts people you follow have made. Click it to bring HackerNewt forward; its menu opens Inbox or Following. On GNOME it needs the AppIndicator extension."
                } else {
                    "Shows how many replies are unread and how many new posts people you follow have made. Click it to bring HackerNewt forward; its menu opens Inbox or Following."
                },
                switch("desktop-tray", tray, p, move |cx| desktop::update(cx, |d| d.tray = !tray)),
                p,
            )
            .into_any_element(),
        );
        if tray {
            rows.push(
                row(
                    "Keep running when the window closes",
                    "Notifications and syncing go on in the background. Open the window again from the icon or the global hotkey; Quit is in the icon's menu.",
                    switch("desktop-keep", keep, p, move |cx| desktop::update(cx, |d| d.keep_running = !keep)),
                    p,
                )
                .into_any_element(),
            );
        }
    } else {
        rows.push(row("Tray icon", "Not on this system: closing the window quits HackerNewt.", div(), p).into_any_element());
    }
    div().child(heading("Tray and window", p)).child(card(rows, p)).into_any_element()
}

fn label(spec: Option<&str>) -> &'static str {
    spec.and_then(|spec| CHOICES.iter().find(|(_, s)| *s == spec)).map_or("Off", |(label, _)| label)
}

pub(super) fn hotkey_section(p: &Palette, cx: &App) -> AnyElement {
    let chosen = desktop::get(cx).hotkey;
    let picker = Button::new("desktop-hotkey").label(label(chosen.as_deref())).outline().small().dropdown_menu(move |menu, _, cx| {
        let chosen = desktop::get(cx).hotkey;
        let menu = menu.item(PopupMenuItem::new("Off").checked(chosen.is_none()).on_click(|_, _, cx| desktop::update(cx, |d| d.hotkey = None)));
        CHOICES.iter().fold(menu, |menu, (label, spec)| {
            menu.item(PopupMenuItem::new(*label).checked(chosen.as_deref() == Some(*spec)).on_click(move |_, _, cx| desktop::update(cx, |d| d.hotkey = Some(spec.to_string()))))
        })
    });
    let mut rows = vec![
        row("Bring HackerNewt forward", "From any app, even with the window closed to the tray: the window comes to the front with the search box ready.", picker, p)
            .into_any_element(),
    ];
    if let Some(why) = desktop::hotkey_failure(cx) {
        rows.push(div().px(px(16.)).pb(px(12.)).text_xs().text_color(p.rose).child(why).into_any_element());
    }
    div().child(heading("Global hotkey", p)).child(card(rows, p)).into_any_element()
}
