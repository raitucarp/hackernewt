//! A small dialog asking for a name: a new or renamed collection, or the
//! username the inbox watches.
//! Enter or the primary button confirms; an empty name is ignored.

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
            if matches!(event, InputEvent::PressEnter { .. }) {
                submit(&enter_input, &on_enter, window, cx);
            }
        })
        .detach();
    let focus = input.read(cx).focus_handle(cx);
    window.open_dialog(cx, move |dialog, _, cx| {
        let p = *Palette::get(cx);
        let (ok_input, ok_done) = (input.clone(), done.clone());
        dialog.title(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(title.clone())).w(px(420.)).child(Input::new(&input)).footer(
            div()
                .flex()
                .justify_end()
                .gap(px(8.))
                .child(pill("name-cancel", "Cancel", AppIcon::WinClose, false, &p).on_click(|_, window, cx| window.close_dialog(cx)))
                .child(pill("name-ok", confirm, AppIcon::Check, true, &p).on_click(move |_, window, cx| submit(&ok_input, &ok_done, window, cx))),
        )
    });
    window.focus(&focus, cx);
}
