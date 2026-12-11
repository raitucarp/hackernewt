//! Latest: the comments posted in the last hour, six hours or day, listed
//! like Show new (each with the replies leading to it, n and p to step
//! through them). Show new needs a last visit; Latest works on any thread,
//! the first time you open it too. The Live activity column can ask for
//! one (see `state::latest`).

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, px};

use super::super::thread::ThreadView;
use super::super::thread_find::Find;
use crate::state::latest::{self, SPANS};
use crate::ui::icons::AppIcon;

impl ThreadView {
    /// List the comments from the last `secs` seconds, named `span`.
    fn show_latest(&mut self, secs: i64, span: &'static str, cx: &mut Context<Self>) {
        let mut find = Find::new_since(hn_cache::now() - secs);
        find.span = Some(span);
        self.find = Some(find);
        self.sync(None, cx);
    }

    /// List the span the Live activity column asked for, if it asked.
    pub(in crate::panels::center) fn latest_wanted(&mut self, cx: &mut Context<Self>) {
        if latest::waiting(self.id, cx)
            && let Some(&(secs, _, span)) = latest::take(cx).and_then(|ix| SPANS.get(ix))
        {
            self.show_latest(secs, span, cx);
        }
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
