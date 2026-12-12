//! Sites you keep scrolling past, under Mute (see `state::site_passes`):
//! each with how many of its stories went by unopened, Mute for a week
//! (a mute with an end, offering Undo) and Not now. Only while there is one.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};

use crate::state::filters::{self, Kind, Which, expiry};
use crate::state::site_passes;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

const WEEK: i64 = 7 * 86_400;

pub(super) fn card(p: &Palette, cx: &App) -> Option<AnyElement> {
    let offers = site_passes::offers(cx);
    if offers.is_empty() {
        return None;
    }
    let rows = offers.into_iter().enumerate().map(|(ix, (site, passed))| {
        let (muted, declined) = (site.clone(), site.clone());
        let mute = pill(SharedString::from(format!("site-offer-mute-{ix}")), "Mute for a week", AppIcon::BellOff, false, p).on_click(move |_, window, cx| {
            let Some(said) = expiry::add_for(Kind::Site, &muted, WEEK, "for a week", cx) else { return };
            let gone = muted.clone();
            crate::ui::undo::offer(said, move |_, cx| filters::remove(Which::Mute, Kind::Site, &gone, cx), window, cx);
        });
        let later = pill(SharedString::from(format!("site-offer-no-{ix}")), "Not now", AppIcon::WinClose, false, p).on_click(move |_, _, cx| site_passes::decline(&declined, cx));
        div()
            .id(SharedString::from(format!("site-offer-{ix}")))
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(14.))
            .py(px(8.))
            .when(ix > 0, |el| el.border_t_1().border_color(p.hairline))
            .child(glyph(AppIcon::Globe, 14., p.muted))
            .child(div().flex_1().min_w_0().truncate().text_sm().text_color(p.text).child(site))
            .child(div().flex_none().text_xs().text_color(p.muted).child(format!("{passed} stories shown, none opened")))
            .child(mute)
            .child(later)
    });
    let head = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .pb(px(6.))
        .child(glyph(AppIcon::Eye, 14., p.subtle))
        .child(div().flex_1().text_sm().text_color(p.muted).child("Sites you keep scrolling past: their stories come by often and you never open one."));
    let list = div().id("site-offers").rounded(px(12.)).border_1().border_color(p.border).bg(p.surface).flex().flex_col().children(rows);
    Some(div().flex().flex_col().py(px(6.)).child(head).child(list).into_any_element())
}
