//! The Muted for a while card under Mute & highlight: every mute with an
//! end and every snoozed story, soonest back first, each with what it is,
//! when it comes back and Wake; Wake all ends them all (see
//! `state::for_a_while`). Only while there is one.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};

use crate::state::filters::Kind;
use crate::state::for_a_while::{self, Away};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

fn what(away: &Away) -> (AppIcon, &'static str) {
    match away {
        Away::Rule(Kind::Person, _) => (AppIcon::User, "person"),
        Away::Rule(Kind::Site, _) => (AppIcon::Globe, "site"),
        Away::Rule(Kind::Word, _) => (AppIcon::Type, "word"),
        Away::Story(_) => (AppIcon::Later, "snoozed story"),
    }
}

pub(super) fn card(p: &Palette, cx: &App) -> Option<AnyElement> {
    let all = for_a_while::list(cx);
    if all.is_empty() {
        return None;
    }
    let now = hn_cache::now();
    let rows = all.iter().enumerate().map(|(ix, (away, until))| {
        let (icon, kind) = what(away);
        let gone = away.clone();
        div()
            .id(SharedString::from(format!("away-{ix}")))
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(14.))
            .py(px(8.))
            .when(ix > 0, |el| el.border_t_1().border_color(p.hairline))
            .child(glyph(icon, 14., p.muted))
            .child(div().flex_1().min_w_0().truncate().text_sm().text_color(p.text).child(for_a_while::name(away, cx)))
            .child(div().flex_none().text_xs().text_color(p.subtle).child(kind))
            .child(div().flex_none().w(px(110.)).text_xs().text_color(p.muted).text_right().child(for_a_while::left(*until, now)))
            .child(pill(SharedString::from(format!("away-wake-{ix}")), "Wake", AppIcon::Bell, false, p).on_click(move |_, _, cx| for_a_while::wake(&gone, cx)))
    });
    let everything: Vec<Away> = all.iter().map(|(a, _)| a.clone()).collect();
    let wake_all = pill("away-wake-all", "Wake all", AppIcon::Bell, false, p).on_click(move |_, _, cx: &mut App| everything.iter().for_each(|a| for_a_while::wake(a, cx)));
    let head = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .pb(px(6.))
        .child(glyph(AppIcon::Clock, 14., p.subtle))
        .child(div().flex_1().text_sm().text_color(p.muted).child("Muted for a while: each comes back by itself when its time is up."))
        .when(all.len() > 1, |el| el.child(wake_all));
    let list = div().id("for-a-while").rounded(px(12.)).border_1().border_color(p.border).bg(p.surface).flex().flex_col().children(rows);
    Some(div().flex().flex_col().py(px(6.)).child(head).child(list).into_any_element())
}
