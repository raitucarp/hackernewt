//! A message with an **Undo** button, for actions that are easy to regret:
//! removing a post from Saved, a note, a story from History, marking a
//! whole feed read. The message goes by itself after a few seconds, like
//! any other; clicking Undo puts things back and closes it.

use std::rc::Rc;

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::notification::Notification;
use gpui_kit::{App, SharedString, Window};

/// Say `message`, offering `undo` until the message goes.
pub fn offer(message: impl Into<SharedString>, undo: impl Fn(&mut Window, &mut App) + 'static, window: &mut Window, cx: &mut App) {
    let undo = Rc::new(undo);
    let note = Notification::new()
        .message(message)
        .action(move |_, _, cx| {
            let (undo, me) = (undo.clone(), cx.entity().downgrade());
            Button::new("undo").label("Undo").primary().on_click(move |_, window, cx| {
                undo(window, cx);
                let _ = me.update(cx, |note, cx| note.dismiss(window, cx));
            })
        })
        // An action keeps a message up; this one still goes by itself.
        .autohide(true);
    window.push_notification(note, cx);
}
