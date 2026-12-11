//! Latest: the comments posted in the last hour, six hours or day, listed
//! like Show new (each with the replies leading to it, n and p to step
//! through them). Show new needs a last visit; Latest works on any thread,
//! the first time you open it too.

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, px};

use super::super::thread::ThreadView;
use super::super::thread_find::Find;
use crate::ui::icons::AppIcon;

/// The spans offered: seconds back, and how the list's line names them.
const SPANS: [(i64, &str, &str); 3] = [(3_600, "In the last hour", "the last hour"), (6 * 3_600, "In the last 6 hours", "the last 6 hours"), (86_400, "Today", "the last day")];

impl ThreadView {
    /// List the comments from the last `secs` seconds, named `span`.
    fn show_latest(&mut self, secs: i64, span: &'static str, cx: &mut Context<Self>) {
        let mut find = Find::new_since(hn_cache::now() - secs);
        find.span = Some(span);
        self.find = Some(find);
        self.sync(None, cx);
    }

    /// The header's Latest button.
    pub(super) fn latest_button(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.weak_entity();
        Button::new("thread-latest")
            .label("Latest")
            .icon(Icon::default().path(AppIcon::Clock.path()))
            .outline()
            .small()
            .rounded_full()
            .h(px(28.))
            .dropdown_menu(move |menu, _, _| {
                SPANS.iter().fold(menu, |menu, (secs, label, span)| {
                    let (view, secs, span) = (view.clone(), *secs, *span);
                    menu.item(PopupMenuItem::new(*label).on_click(move |_, _, cx| {
                        let _ = view.update(cx, |this, cx| this.show_latest(secs, span, cx));
                    }))
                })
            })
            .into_any_element()
    }
}
