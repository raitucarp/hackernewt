//! A copy format's entry in the right-click menu's Copy group: "Copy as
//! Slack" with its keys on the right (Ctrl+Shift+1 for the first nine; see
//! `keys_copy`), so the menu teaches the shortcut.

use gpui_kit::component::Icon;
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::prelude::*;
use gpui_kit::{App, Window, div, px};

use super::icons::AppIcon;
use super::item_menu::copy;
use crate::theme::Palette;

/// The entry for format number `n` (from 0), called `name`, copying `text`.
pub fn entry(n: usize, name: String, text: String) -> PopupMenuItem {
    let label = format!("Copy as {name}");
    let keys = (n < 9).then(|| crate::keys_copy::keys(n).join("+"));
    let shown = label.clone();
    PopupMenuItem::element(move |_: &mut Window, cx: &mut App| {
        let p = Palette::get(cx);
        div().flex().items_center().gap(px(16.)).w_full().child(div().flex_1().child(shown.clone())).children(keys.clone().map(|k| div().text_xs().text_color(p.subtle).child(k)))
    })
    .accessibility_label(label)
    .icon(Icon::default().path(AppIcon::Quill.path()))
    .on_click(move |_, window, cx| copy(text.clone(), &name, window, cx))
}
