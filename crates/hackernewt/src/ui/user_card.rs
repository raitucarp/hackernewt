//! Profile summary: in avatar hover cards (with the profile's banner), and
//! as the tiles of the Profile Updates page (see [`UserCard::fill`]): no
//! banner there, the face beside the name, and the whole card opens the
//! profile.

use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, SharedString, Window, div, px};

use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::avatar::face;
use crate::ui::banner::banner;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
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

    /// As wide as its parent, flat, without a banner and clickable all
    /// over, for a grid of cards.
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

/// Name over @name; opens the profile.
fn names(name: &SharedString, p: &Palette) -> Div {
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .child(div().truncate().text_lg().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(name.clone()))
        .child(div().truncate().text_sm().text_color(p.muted).child(format!("@{name}")))
}

/// Badges, stats, join date and about, or skeletons while loading.
fn details(name: &SharedString, scope: &str, spark: Option<AnyElement>, p: &Palette, cx: &App) -> AnyElement {
    let Some(user) = AppState::users(cx).read(cx).user(name).cloned() else {
        return div().flex().flex_col().gap(px(8.)).child(Skeleton::new().h(px(12.)).w(px(140.))).child(Skeleton::new().h(px(12.)).w(px(200.))).into_any_element();
    };
    let posts = user.submitted.len();
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .children(crate::ui::badges::row(scope, name, p, cx))
        .child(div().flex().flex_wrap().gap_x(px(14.)).gap_y(px(6.)).text_sm().child(stat(AppIcon::Karma, format::compact(user.karma), "karma", p)).child(stat(
            AppIcon::Send,
            format::compact(posts as i64),
            format::noun(posts, "submission", "submissions"),
            p,
        )))
        .child(div().flex().items_center().gap(px(6.)).text_sm().text_color(p.muted).child(glyph(AppIcon::Calendar, 13., p.muted)).child(time::joined(user.created)))
        .children(spark)
        .when_some(user.about.filter(|a| !a.trim().is_empty()), |el, about| {
            el.child(
                div().text_sm().text_color(p.text).child(
                    crate::ui::rich_text::markdown_view(format!("about-{scope}-{name}"), crate::util::html_cache::prepared(&about).markdown, p).max_lines(4).selectable(false),
                ),
            )
        })
        .into_any_element()
}

impl RenderOnce for UserCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Palette::get(cx);
        let name = self.name.clone();
        let open = {
            let name = name.clone();
            move |_: &gpui_kit::ClickEvent, _: &mut Window, cx: &mut App| AppState::go(Route::User(name.to_string()), cx)
        };
        let shell = div().flex().flex_col().rounded(px(16.)).overflow_hidden().bg(p.surface).border_1().border_color(p.border);
        if self.fill {
            let follow = crate::ui::follow::button(format!("tile-follow-{name}"), &name, true, &p, cx);
            let head = div().flex().items_center().gap(px(12.)).child(face(&name, 48., cx)).child(names(&name, &p).flex_1()).child(follow);
            return shell
                .id(SharedString::from(format!("user-tile-{name}")))
                .w_full()
                .p(px(16.))
                .gap(px(12.))
                .cursor_pointer()
                .reach(format!("Open {name}'s profile"), &p)
                .hover(|el| el.border_color(gradient::with_alpha(p.ember, 0.45)).bg(p.surface_hover))
                .on_click(open)
                .child(head)
                .child(details(&name, "tile", crate::ui::sparkline::view("tile", &name, 18., &p, cx), &p, cx))
                .into_any_element();
        }
        let avatar = face(&name, 56., cx).border_4().border_color(p.surface);
        shell
            .w(px(300.))
            .shadow(gradient::elevation(&p))
            .child(banner(&name, 54., &p))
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
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                names(&name, &p)
                                    .flex_1()
                                    .id(SharedString::from(format!("card-name-{name}")))
                                    .cursor_pointer()
                                    .reach(format!("Open {name}'s profile"), &p)
                                    .on_click(open),
                            )
                            .child(crate::ui::follow::button(format!("card-follow-{name}"), &name, true, &p, cx)),
                    )
                    .child(details(&name, "card", crate::ui::sparkline::view("card", &name, 18., &p, cx), &p, cx))
                    .child(div().pt(px(8.)).border_t_1().border_color(p.hairline).child(crate::ui::person_note::line(&name, &p, cx))),
            )
            .into_any_element()
    }
}
