//! "Quiet for…" in the thread header: hush this thread's notifications
//! for a day, three days or a week (see `state::thread_quiet`). While it
//! is quiet the button says how long is left; clicking it ends it.

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, Sizable as _, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, px};

use super::ThreadView;
use crate::state::filters::expiry;
use crate::state::{snooze, thread_quiet};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

const DAY: i64 = 86_400;

impl ThreadView {
    pub(super) fn quiet_button(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let id = self.id;
        if let Some(until) = thread_quiet::until(id, cx) {
            return pill("thread-unquiet", format!("Quiet · {}", expiry::left(until, hn_cache::now())), AppIcon::BellOff, true, p)
                .tooltip(|window, cx| Tooltip::new("Notifications about this thread are hushed. Click to hear them again").build(window, cx))
                .on_click(move |_, window, cx| {
                    thread_quiet::set(id, None, cx);
                    window.push_notification("This thread's notifications are back on", cx);
                })
                .into_any_element();
        }
        Button::new("thread-quiet")
            .label("Quiet for…")
            .icon(Icon::default().path(AppIcon::BellOff.path()))
            .outline()
            .small()
            .rounded_full()
            .h(px(30.))
            .tooltip("Hush notifications about this thread for a while")
            .dropdown_menu(move |menu, _, _| {
                snooze::SPANS.iter().fold(menu, |menu, (days, label)| {
                    let days = *days;
                    menu.item(PopupMenuItem::new(*label).on_click(move |_, window, cx: &mut App| {
                        thread_quiet::set(id, Some(hn_cache::now() + days * DAY), cx);
                        window.push_notification(format!("This thread is quiet {}", snooze::phrase(days)), cx);
                    }))
                })
            })
            .into_any_element()
    }
}
