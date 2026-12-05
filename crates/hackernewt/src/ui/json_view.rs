//! A dialog showing raw JSON in a read-only, highlighted code editor, with
//! a button to copy it all. Text inside can be selected and copied too.

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{Editor, EditorState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Window, div, px};

use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::item_menu;
use crate::ui::pill::pill;

pub fn open(title: String, json: String, window: &mut Window, cx: &mut App) {
    // Built once per opening: the dialog builder may run again.
    let state = cx.new(|cx| EditorState::new(window, cx).language("json").default_value(json.clone()));
    window.open_dialog(cx, move |dialog, _, cx| {
        let p = *Palette::get(cx);
        let json = json.clone();
        dialog
            .title(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(title.clone()))
            .w(px(760.))
            .child(div().h(px(460.)).child(Editor::new(&state).readonly(true).h(px(460.))))
            .footer(
                div()
                    .flex()
                    .justify_end()
                    .child(pill("json-copy", "Copy JSON", AppIcon::Copy, true, &p).on_click(move |_, window, cx| item_menu::copy(json.clone(), "JSON", window, cx))),
            )
    });
}
