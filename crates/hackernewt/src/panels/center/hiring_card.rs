//! The Who is hiring board's header (title, counts, the filter box and
//! switches) and its posting cards.

use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, SharedString, Stateful, div, px};

use super::hiring::HiringView;
use crate::state::hiring::{self, Board, Posting};
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::chip::{Chip, Tone};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::{icon_pill, pill};
use crate::ui::reach::Reach as _;
use crate::ui::rich_text::RichText;
use crate::ui::user_name;
use crate::util::time;

fn switch(id: &'static str, label: &'static str, on: bool, p: &Palette) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(12.))
        .h(px(30.))
        .rounded_full()
        .text_sm()
        .cursor_pointer()
        .reach(label, p)
        .border_1()
        .map(|el| {
            if on {
                el.bg(gradient::with_alpha(p.ember, 0.12)).border_color(p.ember).text_color(p.text)
            } else {
                el.border_color(p.border).text_color(p.muted).hover(|el| el.bg(p.surface_hover))
            }
        })
        .when(on, |el| el.child(glyph(AppIcon::Check, 12., p.ember)))
        .child(label)
}

pub(super) fn header(view: &HiringView, p: &Palette, cx: &mut Context<HiringView>) -> AnyElement {
    let (shown, all) = view.counts();
    let (title, thread) = match view.board() {
        Some(Board::Ready { title, thread, .. }) => (title.trim_start_matches("Ask HN: ").to_string(), Some(*thread)),
        _ => ("Who is hiring?".to_string(), None),
    };
    let count = match view.board() {
        Some(Board::Ready { .. }) if shown == all => format!("{all} postings this month"),
        Some(Board::Ready { .. }) => format!("{shown} of {all} postings"),
        Some(Board::Failed) => "Not found".to_string(),
        _ => "Reading this month's thread…".to_string(),
    };
    let f = &view.filter;
    let switches = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(switch("hiring-remote", "Remote", f.remote, p).on_click(cx.listener(|this, _, _, cx| flip(this, |f| f.remote = !f.remote, cx))))
        .child(switch("hiring-onsite", "Onsite", f.onsite, p).on_click(cx.listener(|this, _, _, cx| flip(this, |f| f.onsite = !f.onsite, cx))))
        .child(switch("hiring-visa", "Visa", f.visa, p).on_click(cx.listener(|this, _, _, cx| flip(this, |f| f.visa = !f.visa, cx))));
    let field = div()
        .id("hiring-find")
        .flex_1()
        .min_w(px(180.))
        .max_w(px(360.))
        .h(px(32.))
        .rounded_full()
        .bg(if p.dark { p.surface } else { p.surface_sunken })
        .border_1()
        .border_color(p.border)
        .child(Input::new(&view.input).appearance(false).cleanable(true).prefix(div().pl(px(10.)).child(glyph(AppIcon::Search, 13., p.muted))).h(px(30.)));
    let actions = div()
        .flex()
        .gap(px(8.))
        .when_some(thread, |el, id| el.child(pill("hiring-thread", "Open thread", AppIcon::Thread, false, p).on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))))
        .child(icon_pill("hiring-refresh", AppIcon::Refresh, "Read the thread again", p).on_click(|_, _, cx| hiring::load(cx)));
    let badge =
        div().size(px(56.)).flex_none().flex().items_center().justify_center().rounded(px(16.)).bg(gradient::accent(p, 135.)).child(glyph(AppIcon::Briefcase, 26., p.on_accent));
    let heading = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(div().truncate().text_xl().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child(title))
        .child(div().text_sm().text_color(p.muted).child(count));
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .px(px(20.))
        .pt(px(18.))
        .pb(px(14.))
        .border_b_1()
        .border_color(p.hairline)
        .child(div().flex().items_center().gap(px(14.)).child(badge).child(heading).child(actions))
        .child(div().flex().flex_wrap().items_center().gap(px(10.)).child(field).child(switches))
        .into_any_element()
}

fn flip(view: &mut HiringView, change: impl FnOnce(&mut hiring::Filter), cx: &mut Context<HiringView>) {
    change(&mut view.filter);
    view.refilter(cx);
}

/// One posting: the company, the first line's parts, flags, the text and who posted it.
pub(super) fn card(posting: &Posting, cx: &App) -> AnyElement {
    let p = *Palette::get(cx);
    let id = posting.id;
    let body = posting.html.split_once("<p>").map(|(_, rest)| rest).unwrap_or_default();
    let flags = [(posting.remote, "Remote", Tone::Lagoon), (posting.onsite, "Onsite", Tone::Amber), (posting.visa, "Visa", Tone::Violet)];
    let parts = posting.fields.iter().take(5).map(|f| Chip::new(SharedString::from(f.clone()), Tone::Neutral));
    let meta = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_xs()
        .text_color(p.subtle)
        .child(user_name::with_card(
            SharedString::from(format!("hiring-by-{id}")).into(),
            posting.by.clone().into(),
            gpui_kit::Anchor::TopLeft,
            div().text_color(p.muted).child(format!("@{}", posting.by)),
        ))
        .child("·")
        .child(time::ago(posting.time))
        .child(div().flex_1())
        .child(
            div()
                .id(SharedString::from(format!("hiring-open-{id}")))
                .flex()
                .items_center()
                .gap(px(4.))
                .text_color(p.ember)
                .cursor_pointer()
                .reach("Open the posting", &p)
                .hover(|el| el.underline())
                .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
                .child(glyph(AppIcon::Comment, 12., p.ember))
                .child("Open the posting"),
        );
    div()
        .p(px(14.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .rounded(px(16.))
        .border_1()
        .border_color(p.border)
        .bg(gradient::panel(&p, 160.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.))
                .child(div().mr(px(4.)).text_base().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(posting.company.clone()))
                .children(parts)
                .children(flags.into_iter().filter(|(on, _, _)| *on).map(|(_, label, tone)| Chip::new(label, tone))),
        )
        .when(!body.is_empty(), |el| el.child(RichText::new(SharedString::from(format!("hiring-text-{id}")), body).clamp(Some(5))))
        .child(meta)
        .into_any_element()
}
