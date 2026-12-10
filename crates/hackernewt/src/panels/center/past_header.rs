//! The top of a past front page: the day, how many stories made it, the
//! previous and next day, a calendar to pick any day, and quick jumps.

use gpui_kit::component::Sizable as _;
use gpui_kit::component::date_picker::DatePicker;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, SharedString, Stateful, div, px};
use jiff::ToSpan as _;
use jiff::civil::Date;

use super::domain::Status;
use super::past::{PastView, go, today};
use crate::theme::{Palette, gradient};
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;
use crate::util::browser;

fn chip(id: &'static str, label: &'static str, active: bool, p: &Palette) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .px(px(12.))
        .h(px(28.))
        .rounded_full()
        .text_xs()
        .cursor_pointer()
        .reach(label, p)
        .border_1()
        .map(|el| {
            if active {
                el.bg(gradient::with_alpha(p.ember, 0.12)).border_color(p.ember).text_color(p.text)
            } else {
                el.border_color(p.border).text_color(p.muted).hover(|el| el.bg(p.surface_hover))
            }
        })
        .child(label)
}

/// Quick jumps back from today.
fn jumps(now: Date) -> [(&'static str, &'static str, Date); 4] {
    let back = |span: jiff::Span| now.checked_sub(span).unwrap_or(now);
    [
        ("past-yesterday", "Yesterday", back(1.day())),
        ("past-week", "A week ago", back(1.week())),
        ("past-month", "A month ago", back(1.month())),
        ("past-year", "A year ago", back(1.year())),
    ]
}

pub fn header(view: &PastView, p: &Palette) -> AnyElement {
    let day = view.day;
    let now = today();
    let count = match view.status {
        Status::Loading => "Finding the stories…".to_string(),
        Status::Failed => "Couldn't load this day".to_string(),
        Status::Ready => format!("{} {} made the front page", view.count(), if view.count() == 1 { "story" } else { "stories" }),
    };
    let title = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(div().truncate().text_xl().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child(day.strftime("%A, %B %-d, %Y").to_string()))
        .child(div().text_sm().text_color(p.muted).child(count));
    let on_hn = format!("{}/front?day={day}", hn_api::endpoints::HN_WEB);
    let prev = day.yesterday().unwrap_or(day);
    let next = day.tomorrow().ok().filter(|d| *d <= now);
    let steps = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(pill("past-prev", "Previous day", AppIcon::Back, false, p).on_click(move |_, _, cx| go(prev, cx)))
        .child(DatePicker::new(&view.picker).small().w(px(200.)))
        .when_some(next, |el, next| el.child(pill("past-next", "Next day", AppIcon::ChevronRight, false, p).on_click(move |_, _, cx| go(next, cx))))
        .child(div().flex_1())
        .child(pill("past-hn", "View on HN", AppIcon::Globe, false, p).on_click(move |_, _, cx| browser::open(&on_hn, cx)));
    let chips = div().flex().flex_wrap().items_center().gap(px(6.)).children(jumps(now).map(|(id, label, at)| chip(id, label, at == day, p).on_click(move |_, _, cx| go(at, cx))));
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .px(px(20.))
        .pt(px(18.))
        .pb(px(14.))
        .border_b_1()
        .border_color(p.hairline)
        .child(div().flex().items_center().gap(px(14.)).child(badge(day, p)).child(title))
        .child(steps)
        .child(chips)
        .into_any_element()
}

/// A tear-off calendar leaf with the month and day.
pub fn badge(day: Date, p: &Palette) -> AnyElement {
    div()
        .size(px(56.))
        .flex_none()
        .flex()
        .flex_col()
        .rounded(px(14.))
        .overflow_hidden()
        .border_1()
        .border_color(p.border)
        .bg(p.surface)
        .child(
            div()
                .h(px(18.))
                .flex()
                .items_center()
                .justify_center()
                .bg(gradient::accent(p, 90.))
                .text_color(p.on_accent)
                .text_xs()
                .font_weight(gpui_kit::FontWeight::BOLD)
                .child(SharedString::from(day.strftime("%b").to_string().to_uppercase())),
        )
        .child(div().flex_1().flex().items_center().justify_center().text_xl().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child(day.day().to_string()))
        .into_any_element()
}
