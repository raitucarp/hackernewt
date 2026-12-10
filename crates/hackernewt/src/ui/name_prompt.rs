//! A small dialog asking for a name: a new or renamed collection, or the
//! username the inbox watches.
//! Enter or the primary button confirms. While the name is empty the
//! button is dimmed and a line under the field says a name is needed.

use std::rc::Rc;

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Focusable as _, SharedString, Window, div, px};

use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

type Done = Rc<dyn Fn(String, &mut Window, &mut App)>;

fn submit(input: &gpui_kit::Entity<InputState>, done: &Done, window: &mut Window, cx: &mut App) {
    let name = input.read(cx).value().trim().to_string();
    if !name.is_empty() {
        window.close_dialog(cx);
        done(name, window, cx);
    }
}

pub fn open(title: impl Into<SharedString>, initial: &str, confirm: &'static str, done: impl Fn(String, &mut Window, &mut App) + 'static, window: &mut Window, cx: &mut App) {
    ask(title, initial, "Collection name", confirm, done, window, cx);
}

/// Like [`open`], with another hint in the empty field.
pub fn ask(
    title: impl Into<SharedString>,
    initial: &str,
    placeholder: &'static str,
    confirm: &'static str,
    done: impl Fn(String, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let title: SharedString = title.into();
    let done: Done = Rc::new(done);
    let input = cx.new(|cx| {
        let mut state = InputState::new(window, cx).placeholder(placeholder);
        state.set_value(initial.to_string(), window, cx);
        state
    });
    let (on_enter, enter_input) = (done.clone(), input.clone());
    window
        .subscribe(&input, cx, move |_, event: &InputEvent, window, cx| {
            match event {
                InputEvent::PressEnter { .. } => submit(&enter_input, &on_enter, window, cx),
                // The button and the hint follow what's typed.
                InputEvent::Change => window.refresh(),
                _ => {}
            }
        })
        .detach();
    let focus = input.read(cx).focus_handle(cx);
    window.open_dialog(cx, move |dialog, _, cx| {
        let p = *Palette::get(cx);
        let (ok_input, ok_done) = (input.clone(), done.clone());
        let empty = input.read(cx).value().trim().is_empty();
        let field = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(Input::new(&input))
            .when(empty, |el| el.child(div().text_xs().text_color(p.subtle).child(format!("Type a name to {}", confirm.to_lowercase()))));
        dialog.title(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(title.clone())).w(px(420.)).child(field).footer(
            div().flex().justify_end().gap(px(8.)).child(pill("name-cancel", "Cancel", AppIcon::WinClose, false, &p).on_click(|_, window, cx| window.close_dialog(cx))).child(
                pill("name-ok", confirm, AppIcon::Check, true, &p)
                    .when(empty, |el| el.opacity(0.45).cursor_default())
                    .on_click(move |_, window, cx| submit(&ok_input, &ok_done, window, cx)),
            ),
        )
    });
    window.focus(&focus, cx);
}
