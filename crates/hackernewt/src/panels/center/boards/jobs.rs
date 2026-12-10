//! An opening, laid out like a job board: the company's logo, the company
//! and its YC batch, the role, then where and how you would work as soft
//! tags; on the right how fresh it is and a quiet Apply button.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, SharedString, div, px};
use hn_api::Item;
use hn_jobs::WorkMode;

use super::logo;
use crate::panels::left::{job_cohort, job_filter::category_label};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};

/// Posted within this many seconds counts as new.
const FRESH: i64 = 48 * 3600;

fn tag(label: String, icon: Option<AppIcon>, strong: bool, p: &Palette) -> Div {
    let ink = if strong { p.lagoon } else { p.muted };
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .px(px(8.))
        .h(px(22.))
        .rounded(px(6.))
        .bg(if strong { gradient::with_alpha(p.lagoon, 0.12) } else { p.surface_sunken })
        .text_xs()
        .text_color(ink)
        .when_some(icon, |el, icon| el.child(glyph(icon, 11., ink)))
        .child(label)
}

pub fn row(item: &Item, p: &Palette, cx: &mut App) -> AnyElement {
    let posting = hn_jobs::parse_title(item.title());
    let company = posting.company.clone().unwrap_or_else(|| "A company".into());
    let role = if posting.roles.is_empty() { posting.raw.clone() } else { posting.roles.join(", ") };
    let mode = posting.work_mode.map(|m| match m {
        WorkMode::Remote => "Remote",
        WorkMode::Hybrid => "Hybrid",
        WorkMode::OnSite => "On-site",
    });
    let mut tags = Vec::new();
    if let Some(mode) = mode {
        tags.push(tag(mode.into(), Some(AppIcon::Globe), mode == "Remote", p));
    }
    if let Some(place) = posting.location.clone() {
        tags.push(tag(place, Some(AppIcon::Pin), false, p));
    }
    if let Some(level) = posting.seniority {
        tags.push(tag(format!("{level:?}"), None, false, p));
    }
    if let Some(area) = posting.category {
        tags.push(tag(category_label(area).into(), None, false, p));
    }
    let main = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(5.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .text_sm()
                .child(div().min_w_0().truncate().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.muted).child(company.clone()))
                .when_some(posting.cohort, |el, c| el.child(job_cohort::chip(c, p))),
        )
        .child(div().text_lg().line_height(px(24.)).font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).line_clamp(2).child(role))
        .when(!tags.is_empty(), |el| el.child(div().flex().flex_wrap().gap(px(6.)).pt(px(2.)).children(tags)))
        .when_some(posting.tagline.clone(), |el, t| el.child(div().text_sm().text_color(p.subtle).line_clamp(1).child(t)));
    let fresh = hn_cache::now() - item.time < FRESH;
    let url = item.link();
    let apply = div()
        .id(SharedString::from(format!("board-apply-{}", item.id)))
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(16.))
        .h(px(34.))
        .rounded(px(10.))
        .bg(gradient::with_alpha(p.ember, if p.dark { 0.13 } else { 0.09 }))
        .text_sm()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(p.ember)
        .hover(|el| el.bg(gradient::with_alpha(p.ember, if p.dark { 0.2 } else { 0.15 })))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            crate::util::browser::open(&url, cx);
        })
        .child("Apply")
        .child(glyph(AppIcon::External, 12., p.ember));
    let side = div()
        .flex_none()
        .flex()
        .flex_col()
        .items_end()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .text_xs()
                .when(fresh, |el| {
                    el.child(
                        div()
                            .px(px(7.))
                            .py(px(1.))
                            .rounded_full()
                            .bg(gradient::with_alpha(p.ember, 0.12))
                            .text_color(p.ember)
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .child("New"),
                    )
                })
                .child(crate::ui::ago::ago(SharedString::from(format!("job-time-{}", item.id)), item.time).text_color(p.subtle)),
        )
        .child(apply);
    div().flex_1().min_w_0().flex().items_center().gap(px(16.)).child(logo(&company, item.url.as_deref(), p, cx)).child(main).child(side).into_any_element()
}
