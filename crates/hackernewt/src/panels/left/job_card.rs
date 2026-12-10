//! One job, stacked for scanning in a narrow column: who is hiring (logo,
//! company, YC batch, age, bookmark) on one line, then the role, then where
//! and how you would work. One accent colour marks what you can act on (apply,
//! saved, new); everything else stays quiet.

use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, SharedString, WeakEntity, Window, div, px};
use hn_jobs::WorkMode;
use hn_sync::JobEntry;

use super::job_cohort;
use super::job_filter::category_label;
use super::jobs::JobsPanel;
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

/// Posted within this many seconds counts as new.
const FRESH: i64 = 48 * 3600;

#[derive(IntoElement)]
pub struct JobCard {
    entry: JobEntry,
    panel: WeakEntity<JobsPanel>,
}

impl JobCard {
    pub fn new(entry: JobEntry, panel: WeakEntity<JobsPanel>) -> Self {
        Self { entry, panel }
    }
}

impl RenderOnce for JobCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Palette::get(cx);
        let JobEntry { item, posting, saved } = self.entry;
        let id = item.id;
        let for_menu = item.clone();
        let company = posting.company.clone().unwrap_or_else(|| "A company".into());
        let initial: String = company.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
        let role = if posting.roles.is_empty() { posting.raw.clone() } else { posting.roles.join(", ") };
        let fresh = hn_cache::now() - item.time < FRESH;
        let apply_url = item.link();
        let panel = self.panel.clone();
        let mode = posting.work_mode.map(|m| match m {
            WorkMode::Remote => "Remote",
            WorkMode::Hybrid => "Hybrid",
            WorkMode::OnSite => "On-site",
        });
        let facts: Vec<String> =
            [mode.map(String::from), posting.location.clone(), posting.seniority.map(|s| format!("{s:?}")), posting.category.map(|c| category_label(c).to_string())]
                .into_iter()
                .flatten()
                .collect();
        let logo = div()
            .size(px(22.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(6.))
            .bg(p.surface_sunken)
            .border_1()
            .border_color(p.border)
            .text_xs()
            .text_color(p.muted)
            .font_weight(gpui_kit::FontWeight::BOLD)
            .child(initial);
        let save = div()
            .id(SharedString::from(format!("job-save-{id}")))
            .size(px(24.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(6.))
            .hover(|el| el.bg(p.surface_sunken))
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                let _ = panel.update(cx, |panel, cx| panel.toggle_saved(id, cx));
            })
            .child(glyph(if saved { AppIcon::BookmarkFilled } else { AppIcon::Bookmark }, 14., if saved { p.ember } else { p.subtle }));
        // Who is hiring, on one line with its logo, the age and the bookmark.
        let company_row = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .text_xs()
            .text_color(p.muted)
            .child(logo)
            .child(div().min_w_0().truncate().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(company))
            .when_some(posting.cohort, |el, c| el.child(job_cohort::chip(c, &p)))
            .child(div().flex_1())
            .when(fresh, |el| el.child(div().flex_none().text_color(p.ember).font_weight(gpui_kit::FontWeight::SEMIBOLD).child("New")))
            .child(crate::ui::ago::ago(SharedString::from(format!("job-card-time-{}", item.id)), item.time).text_color(p.subtle))
            .child(save);
        div()
            .id(SharedString::from(format!("job-{id}")))
            .flex()
            .flex_col()
            .gap(px(5.))
            .px(px(12.))
            .py(px(11.))
            .border_b_1()
            .border_color(p.hairline)
            .cursor_pointer()
            .reach("Open the job", &p)
            .hover(|el| el.bg(p.surface_hover))
            .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
            .child(company_row)
            .child(div().text_base().line_height(px(21.)).font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).line_clamp(2).child(role))
            .when(!facts.is_empty(), |el| {
                el.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .text_xs()
                        .text_color(p.subtle)
                        .child(glyph(AppIcon::Pin, 11., p.subtle))
                        .child(div().truncate().child(facts.join(" · "))),
                )
            })
            .when_some(posting.tagline.clone(), |el, t| el.child(div().text_xs().text_color(p.subtle).line_clamp(2).child(t)))
            .child(
                div()
                    .id(SharedString::from(format!("job-apply-{id}")))
                    .mt(px(4.))
                    .w_full()
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(6.))
                    .rounded(px(8.))
                    .bg(gradient::with_alpha(p.ember, if p.dark { 0.13 } else { 0.09 }))
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(p.ember)
                    .hover(|el| el.bg(gradient::with_alpha(p.ember, if p.dark { 0.2 } else { 0.15 })))
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        crate::util::browser::open(&apply_url, cx);
                    })
                    .child("Apply")
                    .child(glyph(AppIcon::External, 11., p.ember)),
            )
            .context_menu(move |menu, window, cx| crate::ui::item_menu::for_item(menu, &for_menu, window, cx))
    }
}
