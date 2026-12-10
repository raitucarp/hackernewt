//! A launch, laid out like a launch board: the product's logo, its name and
//! tagline, where it lives and who made it, and on the right a comment box
//! and a tall upvote box that lights up once you have voted.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, SharedString, Stateful, div, px};
use hn_api::Item;

use super::{byline, logo, title};
use crate::state::settings_tab::{self, SettingsTab};
use crate::state::{AppState, Route, account};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::util::format;

fn side_box(id: String) -> Stateful<Div> {
    div()
        .id(SharedString::from(id))
        .w(px(56.))
        .h(px(60.))
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(3.))
        .rounded(px(12.))
        .border_1()
        .text_sm()
        .font_weight(gpui_kit::FontWeight::BOLD)
}

fn comments_box(item: &Item, p: &Palette) -> Stateful<Div> {
    let id = item.id;
    side_box(format!("launch-comments-{id}"))
        .border_color(p.border)
        .text_color(p.muted)
        .hover(|el| el.bg(p.surface_sunken))
        .tooltip(|window, cx| Tooltip::new("Open the discussion").build(window, cx))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            AppState::go(Route::Item(id), cx);
        })
        .child(glyph(AppIcon::Comment, 15., p.muted))
        .child(format::compact(item.descendants))
}

fn upvote_box(item: &Item, p: &Palette, cx: &App) -> Stateful<Div> {
    let id = item.id;
    let (signed_in, voted) = (account::user(cx).is_some(), account::voted(id, cx));
    let tip = match (signed_in, voted) {
        (true, true) => "Take back your upvote",
        (true, false) => "Upvote",
        (false, _) => "Sign in to vote",
    };
    let ink = if voted { p.on_accent } else { p.ember };
    side_box(format!("launch-vote-{id}"))
        .map(|el| {
            if voted {
                el.bg(gradient::accent(p, 135.)).border_color(p.ember)
            } else {
                el.border_color(gradient::with_alpha(p.ember, 0.45)).hover(|el| el.bg(gradient::with_alpha(p.ember, 0.1)))
            }
        })
        .text_color(ink)
        .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            if signed_in { account::toggle_vote(id, cx) } else { settings_tab::open(SettingsTab::Account, cx) }
        })
        .child(glyph(AppIcon::Upvote, 16., ink))
        .child(format::compact(account::score(item, cx)))
}

pub fn row(item: &Item, rank: usize, p: &Palette, cx: &mut App) -> AnyElement {
    let (name, tagline) = title::launch(item.title());
    let text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .flex()
                .items_baseline()
                .gap(px(8.))
                .child(div().flex_none().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.subtle).child(format!("{rank}.")))
                .child(div().min_w_0().truncate().text_lg().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(name.to_string())),
        )
        .when_some(tagline, |el, t| el.child(div().text_sm().text_color(p.muted).line_clamp(2).child(title::capitalized(t))))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.))
                .pt(px(4.))
                .child(div().flex().items_center().gap(px(4.)).text_xs().text_color(p.subtle).child(glyph(AppIcon::Globe, 11., p.subtle)).map(|el| match item.domain() {
                    Some(domain) => el.child(crate::ui::domain::link(format!("launch-domain-{}", item.id), domain, p).text_color(p.subtle)),
                    None => el.child("news.ycombinator.com"),
                }))
                .child(byline(item, "launched", p, cx)),
        );
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(14.))
        .child(logo(name, item.url.as_deref(), p, cx))
        .child(text)
        .child(comments_box(item, p))
        .child(upvote_box(item, p, cx))
        .into_any_element()
}
