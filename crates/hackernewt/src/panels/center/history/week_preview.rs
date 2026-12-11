//! The preview before saving your week: Save as Markdown on the Your week
//! card opens a dialog showing the file as it will be written, with
//! buttons that put the Read and Saved lists in or leave them out (lit
//! while in, for the session), and Copy, Save… and Cancel.

use gpui_kit::component::{Theme, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{App, Global, Window, div, px};

use super::week_save;
use crate::state::weekly::Week;
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

/// Which lists go in: the stories read, the posts saved.
struct Lists {
    read: bool,
    saved: bool,
}

impl Global for Lists {}

fn lists(cx: &App) -> (bool, bool) {
    cx.try_global::<Lists>().map_or((true, true), |l| (l.read, l.saved))
}

/// The file as the switches have it now.
fn text(week: &Week, cx: &App) -> String {
    let (read, saved) = week_save::lines(cx);
    let (with_read, with_saved) = lists(cx);
    let day = crate::util::time::day(hn_cache::now());
    week_save::markdown(week, if with_read { &read } else { &[] }, if with_saved { &saved } else { &[] }, &day)
}

fn toggle(change: impl Fn(&mut Lists), window: &mut Window, cx: &mut App) {
    let (read, saved) = lists(cx);
    let mut now = Lists { read, saved };
    change(&mut now);
    cx.set_global(now);
    window.refresh();
}

/// Open the preview for `week`.
pub(super) fn open(week: Week, window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, move |dialog, _, cx| {
        let p = *Palette::get(cx);
        let body = text(&week, cx);
        let (read, saved) = lists(cx);
        // Lit while the list is in.
        let switch = |id: &'static str, label: &'static str, on: bool, flip: fn(&mut Lists)| {
            pill(id, label, if on { AppIcon::Check } else { AppIcon::Plus }, on, &p).on_click(move |_, window, cx| toggle(flip, window, cx))
        };
        let mono = Theme::global(cx).mono_font_family.clone();
        let preview = div()
            .id("history-week-preview")
            .max_h(px(380.))
            .overflow_y_scroll()
            .p(px(12.))
            .rounded(px(10.))
            .bg(p.surface_sunken)
            .font_family(mono)
            .text_xs()
            .text_color(p.text)
            .whitespace_normal()
            .children(body.lines().map(|l| div().min_h(px(16.)).child(l.to_string())));
        let switches = div().flex().gap(px(8.)).child(switch("history-week-with-read", "Stories read", read, |l| l.read = !l.read)).child(switch(
            "history-week-with-saved",
            "Posts saved",
            saved,
            |l| l.saved = !l.saved,
        ));
        let (copy_week, save_week) = (week.clone(), week.clone());
        let footer = div()
            .flex()
            .justify_end()
            .gap(px(8.))
            .child(pill("history-week-cancel", "Cancel", AppIcon::WinClose, false, &p).on_click(|_, window, cx| window.close_dialog(cx)))
            .child(pill("history-week-copy", "Copy", AppIcon::Copy, false, &p).on_click(move |_, window, cx| {
                let text = text(&copy_week, cx);
                window.close_dialog(cx);
                crate::ui::item_menu::copy(text, "your week", window, cx);
            }))
            .child(pill("history-week-write", "Save…", AppIcon::Download, true, &p).on_click(move |_, window, cx| {
                let text = text(&save_week, cx);
                window.close_dialog(cx);
                week_save::write(text, window, cx);
            }));
        dialog
            .title(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child("Your week as Markdown"))
            .w(px(620.))
            .child(div().flex().flex_col().gap(px(12.)).child(switches).child(preview))
            .footer(footer)
    });
}
