//! "Press the new keys": the dialog that changes a shortcut. While it's
//! open, the next key pressed (with any Ctrl, Alt, Shift or Cmd) is caught
//! before it does anything else and shown; Esc alone cancels. It says when
//! another command has the keys (yours wins) and, for a command that works
//! anywhere, refuses plain keys that typing in a field would set off.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, SharedString, Subscription, Window, div, px};

use crate::keys_custom::{self, Command};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

#[derive(Default)]
struct Capture {
    key: Option<String>,
    /// Kept while the dialog is open; dropping it stops catching keys.
    listening: Option<Subscription>,
}

fn chips(key: &str, p: &Palette) -> impl IntoElement {
    div().flex().gap(px(6.)).children(keys_custom::shown(key).into_iter().map(|k| {
        div()
            .min_w(px(34.))
            .h(px(34.))
            .px(px(10.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.))
            .bg(p.surface)
            .border_1()
            .border_b_2()
            .border_color(p.border)
            .text_base()
            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
            .text_color(p.text)
            .child(k)
    }))
}

/// What's wrong with `key` for `c`, if anything, and who else has it.
fn verdict(c: &Command, key: &str, cx: &App) -> (Option<&'static str>, Option<String>) {
    let unsafe_key =
        (!c.reading && !keys_custom::safe_anywhere(key)).then_some("This works anywhere, so it needs Ctrl, Alt (or ⌘) or a function key: a plain key would go off while you type.");
    let other = keys_custom::taken(key, c.id, cx).map(|label| format!("Now used for “{label}”: it will do this instead."));
    (unsafe_key, other)
}

pub fn open(c: Command, window: &mut Window, cx: &mut App) {
    let state: Rc<RefCell<Capture>> = Rc::default();
    let weak = Rc::downgrade(&state);
    let handle = window.window_handle();
    let listening = cx.intercept_keystrokes(move |event, window, cx| {
        let Some(state) = weak.upgrade() else { return };
        if window.window_handle() != handle {
            return;
        }
        let k = &event.keystroke;
        let plain_escape = k.key == "escape" && !k.modifiers.modified();
        if plain_escape {
            state.borrow_mut().listening = None;
            window.close_dialog(cx);
        } else if let Some(key) = keys_custom::from_keystroke(k) {
            state.borrow_mut().key = Some(key);
            window.refresh();
        }
        cx.stop_propagation();
    });
    state.borrow_mut().listening = Some(listening);
    let c = Rc::new(c);
    window.open_dialog(cx, move |dialog, _, cx| {
        let p = *Palette::get(cx);
        let key = state.borrow().key.clone();
        let (problem, other) = key.as_deref().map_or((None, None), |k| verdict(&c, k, cx));
        let shown = match &key {
            Some(key) => chips(key, &p).into_any_element(),
            None => div().text_sm().text_color(p.subtle).child("Press the keys…").into_any_element(),
        };
        let note = |text: String, color| div().text_xs().text_color(color).child(text);
        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .text_sm()
                    .text_color(p.muted)
                    .child(format!("Now: {}", keys_custom::keys(c.id, cx).iter().map(|k| keys_custom::shown(k).join("+")).collect::<Vec<_>>().join(" or "))),
            )
            .child(div().h(px(72.)).flex().items_center().justify_center().rounded(px(12.)).bg(p.surface_sunken).border_1().border_color(p.hairline).child(shown))
            .children(problem.map(|t| note(t.to_string(), p.rose)))
            .children(other.map(|t| note(t, p.amber)))
            .child(note("Esc cancels. Keys with Ctrl, Alt, Shift or ⌘ work too.".into(), p.subtle));
        let ready = key.is_some() && problem.is_none();
        let (save_state, save_c) = (state.clone(), c.clone());
        let save = pill("key-save", "Use these keys", AppIcon::Check, true, &p).when(!ready, |el| el.opacity(0.45).cursor_default()).on_click(move |_, window, cx| {
            let key = save_state.borrow().key.clone();
            let Some(key) = key.filter(|k| verdict(&save_c, k, cx).0.is_none()) else { return };
            save_state.borrow_mut().listening = None;
            keys_custom::set(save_c.id, Some(key.clone()), cx);
            window.close_dialog(cx);
            window.push_notification(format!("{} is now {}", save_c.label.split(':').next().unwrap_or_default(), keys_custom::shown(&key).join("+")), cx);
        });
        let cancel_state = state.clone();
        let cancel = pill("key-cancel", "Cancel", AppIcon::WinClose, false, &p).on_click(move |_, window, cx| {
            cancel_state.borrow_mut().listening = None;
            window.close_dialog(cx);
        });
        let title: SharedString = format!("New keys for “{}”", c.label.split(':').next().unwrap_or_default()).into();
        dialog
            .title(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(title))
            .w(px(460.))
            .child(body)
            .footer(div().flex().justify_end().gap(px(8.)).child(cancel).child(save))
    });
}
