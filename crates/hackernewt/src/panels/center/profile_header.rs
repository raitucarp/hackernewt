//! The top of a profile: the full header (banner, avatar, name, badges,
//! about, joined, stats) and the compact bar that stays pinned once that header
//! has scrolled away, so who you are reading is never lost.

use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, SharedString, div, px};
use hn_api::{User, endpoints};

use crate::theme::{Palette, gradient};
use crate::ui::avatar::face;
use crate::ui::banner::banner;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
use crate::util::{format, time};

/// Scrolled this far, the full header's name is gone: pin the bar.
pub(super) const PIN_AFTER: f32 = 190.;

fn stat(value: String, label: &'static str, p: &Palette) -> impl IntoElement {
    div().flex().gap(px(4.)).text_sm().child(div().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(value)).child(div().text_color(p.muted).child(label))
}

/// "View on HN": the profile in the browser.
fn web_button(id: &'static str, name: &SharedString, p: &Palette) -> impl IntoElement {
    let name = name.clone();
    button(id, AppIcon::Globe, "View on HN", p, move |cx| crate::util::browser::open(&endpoints::user_web(&name), cx))
}

/// "Search their posts": `by:name` in the title bar's search.
fn search_button(id: &'static str, name: &SharedString, p: &Palette) -> impl IntoElement {
    let name = name.clone();
    button(id, AppIcon::Search, "Search their posts", p, move |cx| crate::panels::titlebar::ask(format!("by:{name} "), cx))
}

/// A round button beside the follow button.
fn button(id: &'static str, icon: AppIcon, label: &'static str, p: &Palette, run: impl Fn(&mut App) + 'static) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .px(px(14.))
        .h(px(32.))
        .rounded_full()
        .border_1()
        .border_color(p.border)
        .bg(p.surface)
        .text_sm()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .cursor_pointer()
        .reach(label, p)
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, _, cx| run(cx))
        .child(glyph(icon, 14., p.text))
        .child(label)
}

/// The full header at the top of the page.
pub(super) fn full(name: &SharedString, user: Option<&User>, p: &Palette, cx: &mut App) -> AnyElement {
    let p = *p;
    let avatar = face(name, 96., cx).border_4().border_color(p.surface);
    div()
        .flex()
        .flex_col()
        .child(banner(name, 120., &p).border_b_1().border_color(p.hairline))
        .child(
            div().px(px(20.)).mt(px(-48.)).flex().items_end().justify_between().child(avatar).child(
                div()
                    .mb(px(8.))
                    .flex()
                    .gap(px(8.))
                    .child(crate::ui::follow::button("profile-follow", name, false, &p, cx))
                    .child(search_button("profile-search", name, &p))
                    .child(web_button("profile-web", name, &p)),
            ),
        )
        .child(
            div()
                .px(px(20.))
                .pt(px(12.))
                .pb(px(16.))
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(div().text_xl().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child(name.clone()))
                        .child(div().text_sm().text_color(p.muted).child(format!("@{name}"))),
                )
                .children(crate::ui::badges::row("profile", name, &p, cx))
                .when_some(user.and_then(|u| u.about.clone()).filter(|a| !a.trim().is_empty()), |el, about| {
                    el.child(div().text_sm().text_color(p.text).child(crate::ui::rich_text::markdown_view(
                        format!("profile-about-{name}"),
                        crate::util::html_cache::prepared(&about).markdown,
                        &p,
                    )))
                })
                .when_some(user, |el, u| {
                    el.child(div().flex().items_center().gap(px(6.)).text_sm().text_color(p.muted).child(glyph(AppIcon::Calendar, 14., p.muted)).child(time::joined(u.created)))
                        .child(div().flex().gap(px(18.)).child(stat(format::compact(u.karma), "karma", &p)).child(stat(
                            format::compact(u.submitted.len() as i64),
                            format::noun(u.submitted.len(), "submission", "submissions"),
                            &p,
                        )))
                        .children(crate::ui::sparkline::view("profile", name, 26., &p, cx))
                        .children(crate::ui::karma_chart::chart(name, &p, cx))
                        .child(div().max_w(px(420.)).child(crate::ui::person_note::line(name, &p, cx)))
                }),
        )
        .context_menu({
            let (name, user) = (name.to_string(), user.cloned());
            move |menu, _, cx| crate::ui::item_menu::for_user(menu, &name, user.as_ref(), crate::state::follows::follows(&name, cx))
        })
        .into_any_element()
}

/// The pinned bar: the banner's colours behind a small face, the name and
/// the same facts in one line.
pub(super) fn pinned(name: &SharedString, user: Option<&User>, p: &Palette, cx: &mut App) -> Div {
    let p = *p;
    let facts = user.map(|u| {
        format!(
            "{} karma · {} {} · {}",
            format::compact(u.karma),
            format::compact(u.submitted.len() as i64),
            format::noun(u.submitted.len(), "submission", "submissions"),
            time::joined(u.created)
        )
    });
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(56.))
        .overflow_hidden()
        .border_b_1()
        .border_color(p.hairline)
        .shadow(gradient::elevation(&p))
        .child(banner(name, 56., &p).absolute().top_0().left_0())
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(16.))
                .bg(gradient::with_alpha(p.surface, 0.78))
                .child(face(name, 32., cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().text_sm().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).truncate().child(format!("{name}  ·  @{name}")))
                        .when_some(facts, |el, facts| el.child(div().text_xs().text_color(p.muted).truncate().child(facts))),
                )
                .child(crate::ui::follow::button("profile-follow-pinned", name, false, &p, cx))
                .child(search_button("profile-search-pinned", name, &p))
                .child(web_button("profile-web-pinned", name, &p)),
        )
}
