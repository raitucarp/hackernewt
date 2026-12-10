//! Messages from places with no window at hand (a finished network call):
//! shown in HackerNewt's window, with an optional button.

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::notification::Notification;
use gpui_kit::{App, SharedString};

/// A button on the message: its label, and what it runs.
pub type Action = (&'static str, fn(&mut App));

/// Show `message`; `action` adds a button with its label that runs it.
pub fn show(message: String, action: Option<Action>, cx: &mut App) {
    let Some(window) = cx.active_window().or_else(|| cx.windows().first().copied()) else { return };
    let _ = window.update(cx, |_, window, cx| {
        let mut note = Notification::new().message(SharedString::from(message)).autohide(true);
        if let Some((label, run)) = action {
            note = note.action(move |_, _, cx| {
                let me = cx.entity().downgrade();
                Button::new("toast-action").primary().label(label).on_click(move |_, window, cx| {
                    run(cx);
                    let _ = me.update(cx, |note, cx| note.dismiss(window, cx));
                })
            });
        }
        window.push_notification(note, cx);
    });
}
