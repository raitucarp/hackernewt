//! Left column: navigation on top (compact; pinned threads first, see
//! `pinned`), live job board below.

mod arrange;
mod job_card;
pub(crate) mod job_cohort;
pub(crate) mod job_filter;
mod jobs;
mod my_feeds;

pub use my_feeds::remove as remove_feed;
mod nav;
mod pages;
mod pinned;
mod searches;

use gpui_kit::component::resizable::{resizable_panel, v_resizable};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Render, Subscription, Window, div, px};
use hn_api::StoryList;

use crate::state::{AppState, Route, collections, inbox, left_rows, watching};
use crate::theme::{Palette, gradient};
use crate::ui::icons::AppIcon;
use crate::ui::panel_header::PanelHeader;
use jobs::JobsPanel;

pub struct LeftPanel {
    hovered: Option<StoryList>,
    jobs: Entity<JobsPanel>,
    _nav: Subscription,
    _saved: Subscription,
    _inbox: Subscription,
    _watching: Subscription,
    _rising: Subscription,
    _pinned: Subscription,
    _items: Subscription,
}

impl LeftPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let nav = cx.observe(&AppState::nav(cx), |_, _, cx| cx.notify());
        let saved = cx.observe_global::<collections::Collections>(|_, cx| cx.notify());
        let inbox = cx.observe_global::<inbox::Inbox>(|_, cx| cx.notify());
        let watched = cx.observe_global::<watching::Watching>(|_, cx| cx.notify());
        let rising = cx.observe_global::<crate::state::rising::Announced>(|_, cx| cx.notify());
        let pins = cx.observe_global::<crate::state::pinned::Pinned>(|_, cx| cx.notify());
        // A pinned story's title and new comments come with it.
        let items = cx.subscribe(&AppState::items(cx), |_, _, changed: &crate::state::batch::Changed<hn_api::ItemId>, cx| {
            if changed.touches(crate::state::pinned::list(cx).iter().map(|p| &p.id)) {
                cx.notify();
            }
        });
        let jobs = cx.new(|cx| JobsPanel::new(window, cx));
        Self { hovered: None, jobs, _nav: nav, _saved: saved, _inbox: inbox, _watching: watched, _rising: rising, _pinned: pins, _items: items }
    }

    pub(crate) fn set_hovered(&mut self, list: Option<StoryList>, cx: &mut Context<Self>) {
        if self.hovered != list {
            self.hovered = list;
            cx.notify();
        }
    }
}

impl Render for LeftPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let root = AppState::nav(cx).read(cx).root().clone();
        let active = match root {
            Route::Feed(list) => Some(list),
            _ => None,
        };
        let saved = pages::saved(collections::library(cx).all().len());
        let following = pages::following(crate::state::follows::list(cx).people.len(), crate::state::follows::unseen_count(cx));
        let watched = pages::watching(watching::list(cx).stories.len(), watching::fresh_count(cx), crate::state::caught_up::since(cx).map_or(0, |(n, _)| n));
        let history = pages::history(crate::state::reading::count(cx));
        let (unread, queued) = crate::state::read_later::counts(cx);
        let later_route = Route::Saved(Some(crate::state::read_later::ID.to_string()));
        let replies = pages::inbox(inbox::name(cx).as_deref(), inbox::unread(cx));
        let mut mine = vec![
            ("saved", nav::page(saved, matches!(root, Route::Saved(_)) && root != later_route, &p)),
            ("later", nav::page(pages::later(unread, queued), root == later_route, &p)),
            ("watching", nav::page(watched, root == Route::Watching, &p)),
            ("history", nav::page(history, root == Route::History, &p)),
            ("highlights", nav::page(pages::highlights(crate::state::highlights::list(cx).len()), root == Route::Highlights, &p)),
            ("following", nav::page(following, root == Route::Following, &p)),
            ("inbox", nav::page(replies, root == Route::Inbox, &p)),
        ];
        let mut feeds: Vec<(&'static str, gpui_kit::AnyElement)> = StoryList::ALL.iter().map(|list| (list.key(), nav::item(*list, active, self.hovered, &p, cx))).collect();
        feeds.push(("rising", nav::page(pages::rising(crate::state::rising::climbing(cx)), root == Route::Rising, &p)));
        feeds.push(("digest", nav::page(pages::digest(), root == Route::Digest, &p)));
        feeds.push(("past", nav::page(pages::past(), matches!(root, Route::Past(_)), &p)));
        feeds.push(("hiring", nav::page(pages::hiring(), root == Route::Hiring, &p)));
        let feeds = arrange::ordered(&left_rows::feeds(), &mut feeds, &p, cx);
        let mine = arrange::ordered(&left_rows::PAGES, &mut mine, &p, cx);
        let navigation = div()
            .size_full()
            .flex()
            .flex_col()
            .rounded(px(18.))
            .bg(gradient::panel(&p, 200.))
            .border_1()
            .border_color(p.hairline)
            .child(
                PanelHeader::new(AppIcon::Globe, "Discover")
                    .trailing(
                        crate::ui::pill::icon_pill("nav-surprise", AppIcon::Dice, "Surprise me: a good story you haven't read", &p)
                            .on_click(|_, window, cx| crate::state::surprise::go(window, cx)),
                    )
                    .trailing(
                        crate::ui::pill::icon_pill("nav-submit", AppIcon::Plus, "Submit a story", &p)
                            .on_click(|_, _, cx| crate::state::AppState::go(crate::state::Route::Submit, cx)),
                    )
                    .trailing(
                        crate::ui::pill::icon_pill("nav-settings", AppIcon::Settings, "Settings (Ctrl+,)", &p)
                            .on_click(|_, _, cx| crate::state::AppState::go(crate::state::Route::Settings, cx)),
                    ),
            )
            .child(
                div()
                    .id("nav-scroll")
                    .flex_1()
                    .overflow_y_scrollbar()
                    .px(px(8.))
                    .pb(px(8.))
                    .children(pinned::section(&root, &p, cx))
                    .children(feeds)
                    .children(my_feeds::section(&root, &p, cx))
                    .child(div().mx(px(12.)).my(px(6.)).h(px(1.)).bg(p.hairline))
                    .children(mine)
                    .children(searches::section(&p, cx)),
            )
            .child(div().px(px(16.)).py(px(10.)).border_t_1().border_color(p.hairline).child(crate::ui::credits::byline("nav-byline", &p)));
        v_resizable("left-split")
            .child(resizable_panel().size(px(318.)).size_range(px(220.)..px(420.)).child(navigation))
            .child(resizable_panel().child(div().size_full().pt(px(10.)).child(self.jobs.clone())))
    }
}
