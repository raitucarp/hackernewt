//! Collapsed replies: a thread shows only its direct replies, each on its
//! own without the conversation under it, to skim a long thread. The
//! header's button or C switches it; the choice is remembered.

use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Stateful, Window};

use super::cards::Shape;
use super::thread::ThreadView;
use crate::state::prefs;
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

/// How a reply's card is cut: as the comment settings say, or, collapsed,
/// the reply alone.
pub fn shape(collapsed: bool, since: Option<i64>, cx: &App) -> Shape {
    let shape = Shape { since, ..Shape::from_prefs(cx) };
    if collapsed { Shape { branches: 0, ..shape } } else { shape }
}

impl ThreadView {
    /// The shape of this thread's reply cards.
    pub(super) fn reply_shape(&self, cx: &App) -> Shape {
        shape(prefs::get(cx).collapse_replies, self.last_visit(), cx)
    }

    /// C: collapse the replies, or show the conversations under them again.
    pub fn toggle_collapse(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use gpui_kit::component::WindowExt as _;
        let collapsed = !prefs::get(cx).collapse_replies;
        prefs::update(cx, |p| p.collapse_replies = collapsed);
        window.push_notification(if collapsed { "Replies collapsed: direct replies only" } else { "Replies expanded" }, cx);
    }

    /// The header's button.
    pub(super) fn collapse_pill(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let collapsed = prefs::get(cx).collapse_replies;
        let (label, icon) = if collapsed { ("Expand replies", AppIcon::Plus) } else { ("Collapse replies", AppIcon::Minus) };
        pill("thread-collapse", label, icon, collapsed, p).on_click(cx.listener(|this, _, window, cx| this.toggle_collapse(window, cx)))
    }
}
