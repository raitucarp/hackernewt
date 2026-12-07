//! Profile summary: in avatar hover cards, and as the tiles of the
//! Profile Updates page (full width there, see [`UserCard::fill`]).

use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::prelude::*;
use gpui_kit::{App, SharedString, Window, div, px};

use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::avatar::face;
use crate::ui::banner::banner;
use crate::ui::icons::{AppIcon, glyph};
use crate::util::{format, time};

#[derive(IntoElement)]
pub struct UserCard {
    name: SharedString,
    fill: bool,
}

impl UserCard {
    pub fn new(name: SharedString) -> Self {
        Self { name, fill: false }
    }

    /// As wide as its parent, flat (no shadow), for a grid of cards.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }
}

fn stat(icon: AppIcon, value: String, label: &'static str, p: &Palette) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .child(glyph(icon, 13., p.ember))
        .child(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(value))
        .child(div().text_color(p.muted).child(label))
}

impl RenderOnce for UserCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Palette::get(cx);
        let user = AppState::users(cx).read(cx).user(&self.name).cloned();
        let avatar = face(&self.name, 56., cx).border_4().border_color(p.surface);
        let name = self.name.clone();
        let body = match user {
            None => div().flex().flex_col().gap(px(8.)).child(Skeleton::new().h(px(12.)).w(px(140.))).child(Skeleton::new().h(px(12.)).w(px(200.))),
            Some(user) => div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(div().flex().flex_wrap().gap_x(px(14.)).gap_y(px(6.)).text_sm().child(stat(AppIcon::Karma, format::compact(user.karma), "karma", &p)).child(stat(
                    AppIcon::Send,
                    format::compact(user.submitted.len() as i64),
                    format::noun(user.submitted.len(), "submission", "submissions"),
                    &p,
                )))
                .child(div().flex().items_center().gap(px(6.)).text_sm().text_color(p.muted).child(glyph(AppIcon::Calendar, 13., p.muted)).child(time::joined(user.created)))
                .when_some(user.about.filter(|a| !a.trim().is_empty()), |el, about| {
                    el.child(div().text_sm().text_color(p.text).child(
                        crate::ui::rich_text::markdown_view(format!("about-{}", self.name), crate::util::html_cache::prepared(&about).markdown, &p).max_lines(4).selectable(false),
                    ))
                }),
        };
        div()
            .map(|el| if self.fill { el.w_full() } else { el.w(px(300.)).shadow(gradient::elevation(&p)) })
            .flex()
            .flex_col()
            .rounded(px(16.))
            .overflow_hidden()
            .bg(p.surface)
            .border_1()
            .border_color(p.border)
            .child(banner(&self.name, if self.fill { 64. } else { 54. }, &p))
            .child(
                div()
                    .px(px(16.))
                    .pb(px(16.))
                    .mt(px(-28.))
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(avatar)
                    .child(
                        div()
                            .id(SharedString::from(format!("card-name-{name}")))
                            .cursor_pointer()
                            .on_click(move |_, _, cx| AppState::go(Route::User(name.to_string()), cx))
                            .flex()
                            .flex_col()
                            .child(div().text_lg().font_weight(gpui_kit::FontWeight::BOLD).child(self.name.clone()))
                            .child(div().text_sm().text_color(p.muted).child(format!("@{}", self.name))),
                    )
                    .child(body),
            )
    }
}
