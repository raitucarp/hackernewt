//! "Mute for a while" on a site's page: the site's stories leave every
//! feed for a day, three days or a week, or until this evening, the
//! weekend or Monday morning (see `ui::snooze_person::spans`), then come
//! back by themselves. Once muted, the button says so, with the time left
//! when it ends, and clicking it unmutes the site.

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, px};

use crate::state::filters::{self, Kind, Which, expiry};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

pub(super) fn button(domain: &str, p: &Palette, cx: &App) -> AnyElement {
    let site = domain.to_string();
    if !filters::lists(cx).mute.sites.iter().any(|s| s.eq_ignore_ascii_case(domain)) {
        return Button::new("domain-mute")
            .label("Mute for a while")
            .icon(Icon::default().path(AppIcon::BellOff.path()))
            .outline()
            .small()
            .rounded_full()
            .h(px(32.))
            .dropdown_menu(move |menu, _, _| crate::ui::snooze_person::spans(menu, Kind::Site, site.clone()))
            .into_any_element();
    }
    let label = match expiry::ends(Kind::Site, domain, cx) {
        Some(until) => format!("Muted · {}", expiry::left(until, hn_cache::now())),
        None => "Muted".to_string(),
    };
    pill("domain-unmute", label, AppIcon::BellOff, false, p)
        .tooltip(|window, cx| Tooltip::new("Unmute this site").build(window, cx))
        .on_click(move |_, _, cx| filters::remove(Which::Mute, Kind::Site, &site, cx))
        .into_any_element()
}
