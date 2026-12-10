//! The live job board. Fetching and title parsing happen on the sync
//! runtime's threads; this view only receives finished entries.

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Render, SharedString, Subscription, Task, Window, div, px};
use hn_api::ItemId;
use hn_sync::{JobEntry, Snapshot, StreamStatus};

use super::job_card::JobCard;
use super::job_filter::{self, Filters, Scope, category_label};
use crate::state::AppState;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::live_dot::live_dot;
use crate::ui::offline_note;
use crate::ui::panel_header::PanelHeader;
use crate::ui::reach::Reach as _;
use crate::ui::skeleton::PostSkeleton;

pub struct JobsPanel {
    entries: Vec<JobEntry>,
    status: StreamStatus,
    filters: Filters,
    search: Entity<InputState>,
    _feed: Task<()>,
    _search: Subscription,
}

impl JobsPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search roles, companies, batches…"));
        let sub = cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        let rx = AppState::hub(cx).watch_jobs();
        let feed = cx.spawn(async move |this, cx| {
            while let Ok(snapshot) = rx.recv_async().await {
                let alive = this.update(cx, |this, cx| {
                    match snapshot {
                        Snapshot::Status(status) => this.status = status,
                        Snapshot::Data(entries) => this.entries = entries,
                    }
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        Self { entries: Vec::new(), status: StreamStatus::Connecting, filters: Filters::default(), search, _feed: feed, _search: sub }
    }

    pub fn toggle_saved(&mut self, id: ItemId, cx: &mut Context<Self>) {
        let saved = AppState::hub(cx).toggle_saved_job(id);
        if let Some(entry) = self.entries.iter_mut().find(|e| e.item.id == id) {
            entry.saved = saved;
        }
        cx.notify();
    }

    /// All · Remote · YC · Saved, as one quiet segmented control.
    fn scopes(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div().flex().p(px(3.)).gap(px(2.)).rounded(px(10.)).bg(p.surface_sunken).border_1().border_color(p.hairline).children(Scope::ALL.map(|scope| {
            let active = self.filters.scope == scope;
            div()
                .id(SharedString::from(format!("job-scope-{}", scope.label())))
                .flex_1()
                .h(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(7.))
                .text_xs()
                .font_weight(gpui_kit::FontWeight::MEDIUM)
                .cursor_pointer()
                .reach(scope.label(), p)
                .map(|el| {
                    if active {
                        el.bg(p.surface).text_color(p.text).shadow_sm()
                    } else {
                        el.text_color(p.muted).hover(|el| el.text_color(p.text))
                    }
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.filters = Filters { scope, category: None };
                    cx.notify();
                }))
                .child(scope.label())
        }))
    }

    /// Kinds of role on offer right now, with counts; click again to clear.
    fn categories(&self, query: &str, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let counts = job_filter::category_counts(&self.entries, self.filters.scope, query);
        div().flex().flex_wrap().gap_x(px(10.)).gap_y(px(4.)).children(counts.into_iter().map(|(category, n)| {
            let active = self.filters.category == Some(category);
            div()
                .id(SharedString::from(format!("job-cat-{}", category_label(category))))
                .flex()
                .gap(px(3.))
                .text_xs()
                .cursor_pointer()
                .reach(category_label(category), p)
                .text_color(if active { p.ember } else { p.muted })
                .when(active, |el| el.font_weight(gpui_kit::FontWeight::SEMIBOLD))
                .hover(|el| el.text_color(p.text))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.filters.category = if this.filters.category == Some(category) { None } else { Some(category) };
                    cx.notify();
                }))
                .child(category_label(category))
                .child(div().text_color(p.subtle).child(n.to_string()))
        }))
    }
}

impl Render for JobsPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let query = self.search.read(cx).value().to_string();
        let visible = job_filter::apply(&self.entries, self.filters, &query);
        let count = visible.len();
        let weak = cx.entity().downgrade();
        let list = div().id("jobs-scroll").flex_1().overflow_y_scrollbar().border_t_1().border_color(p.hairline).flex().flex_col();
        let list = if self.entries.is_empty() && self.status == StreamStatus::Offline {
            list.child(div().p(px(16.)).text_sm().text_color(p.muted).child(offline_note::waiting(self.status, "", "Jobs")))
        } else if self.entries.is_empty() {
            list.children((0..4).map(|_| PostSkeleton::new(2)))
        } else if visible.is_empty() {
            list.child(div().p(px(16.)).text_sm().text_color(p.muted).child("No jobs match. Try another filter or clear the search."))
        } else {
            list.children(visible.into_iter().map(|entry| JobCard::new(entry.clone(), weak.clone())))
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .rounded(px(18.))
            .bg(gradient::panel(&p, 20.))
            .border_1()
            .border_color(p.hairline)
            .child(PanelHeader::new(AppIcon::NavJobs, "Job board").trailing(div().text_xs().text_color(p.subtle).child(format!("{count} open"))).trailing(live_dot(
                "jobs-live",
                self.status,
                &p,
            )))
            .child(
                div().px(px(10.)).pb(px(8.)).child(
                    div()
                        .h(px(34.))
                        .rounded(px(10.))
                        .bg(p.surface_sunken)
                        .border_1()
                        .border_color(p.border)
                        .child(Input::new(&self.search).appearance(false).cleanable(true).prefix(div().pl(px(10.)).child(glyph(AppIcon::Search, 14., p.muted))).h(px(32.))),
                ),
            )
            .child(div().flex().flex_col().gap(px(8.)).px(px(10.)).pb(px(10.)).child(self.scopes(&p, cx)).child(self.categories(&query, &p, cx)))
            .child(list)
    }
}
