//! Which view each route shows, and the title over it. Feeds are always
//! kept. Other pages are kept for a while too, and Back or Forward to one
//! finds it as it was left, scrolled and selected; going to a page anew
//! (clicking a link to it) starts it afresh, as in a browser.

use gpui_kit::prelude::*;
use gpui_kit::{AnyView, Context, SharedString, Window};

use super::current::Current;
use super::domain::DomainView;
use super::feed::FeedView;
use super::inbox::InboxView;
use super::live::LiveView;
use super::profile::ProfileView;
use super::profiles::ProfilesView;
use super::saved::SavedView;
use super::settings::SettingsView;
use super::thread::ThreadView;
use super::{CenterPanel, following, history, rising, stories, submit, watching};
use crate::state::Route;

#[path = "highlights.rs"]
mod highlights;

/// Pages kept for Back and Forward.
const KEEP: usize = 12;

/// A page as shown: its view, kept typed, and its title.
pub(super) type Page = (Current, AnyView, SharedString);

impl CenterPanel {
    /// The page for `route`: with `reuse` (going back or forward to it),
    /// the one left there; otherwise a new one.
    pub(super) fn view_for(&mut self, route: Route, reuse: bool, window: &mut Window, cx: &mut Context<Self>) -> Page {
        let kept = self.kept.iter().position(|(r, _)| *r == route);
        let page = match kept {
            Some(at) if reuse => self.kept.remove(at).1,
            _ => self.make(route.clone(), window, cx),
        };
        self.kept.retain(|(r, _)| *r != route);
        self.kept.push((route, page.clone()));
        if self.kept.len() > KEEP {
            self.kept.remove(0);
        }
        page
    }

    fn make(&mut self, route: Route, window: &mut Window, cx: &mut Context<Self>) -> Page {
        match route {
            Route::Feed(list) => {
                let feed = self.feeds.entry(list).or_insert_with(|| cx.new(|cx| FeedView::new(list, cx))).clone();
                (Current::Feed(feed.clone()), feed.into(), list.label().into())
            }
            Route::Item(id) => {
                let thread = cx.new(|cx| ThreadView::new(id, window, cx));
                (Current::Thread(thread.clone()), thread.into(), "Thread".into())
            }
            Route::User(name) => (Current::Other, cx.new(|cx| ProfileView::new(name.clone(), cx)).into(), format!("@{name}").into()),
            Route::Domain(domain) => (Current::Other, cx.new(|cx| DomainView::new(domain.clone(), cx)).into(), domain.into()),
            Route::Saved(filter) => {
                let title = if filter.as_deref() == Some(crate::state::read_later::ID) { "Read later" } else { "Saved" };
                let page = cx.new(|cx| SavedView::new(filter.clone(), window, cx));
                (Current::Saved(page.clone()), page.into(), title.into())
            }
            Route::Inbox => (Current::Other, cx.new(InboxView::new).into(), "Inbox".into()),
            Route::Profiles => (Current::Other, cx.new(ProfilesView::new).into(), "Profile Updates".into()),
            Route::Live => (Current::Other, cx.new(LiveView::new).into(), "Live activity".into()),
            Route::Following => (Current::Other, cx.new(following::FollowingView::new).into(), "Following".into()),
            Route::Rising => {
                let rising = cx.new(rising::RisingView::new);
                (Current::Rising(rising.clone()), rising.into(), "Rising".into())
            }
            Route::Digest => {
                let page = cx.new(|cx| stories::StoriesView::new(stories::Listing::Digest, cx));
                (Current::Stories(page.clone()), page.into(), "Daily digest".into())
            }
            Route::Custom(id) => {
                let name = crate::state::custom_feeds::get(&id, cx).map_or_else(|| "Feed".to_string(), |f| f.name);
                let page = cx.new(|cx| stories::StoriesView::new(stories::Listing::Custom(id.clone()), cx));
                (Current::Stories(page.clone()), page.into(), name.into())
            }
            Route::Watching => {
                let page = cx.new(watching::WatchingView::new);
                (Current::Watching(page.clone()), page.into(), "Watching".into())
            }
            Route::History => {
                let page = cx.new(|cx| history::HistoryView::new(window, cx));
                (Current::History(page.clone()), page.into(), "History".into())
            }
            Route::Highlights => (Current::Other, cx.new(|cx| highlights::HighlightsView::new(window, cx)).into(), "Highlights".into()),
            Route::Past(day) => (Current::Other, cx.new(|cx| super::past::PastView::new(day, window, cx)).into(), "Past front pages".into()),
            Route::Hiring => (Current::Other, cx.new(|cx| super::hiring::HiringView::new(window, cx)).into(), "Who is hiring".into()),
            Route::Submit => (Current::Other, cx.new(|cx| submit::SubmitView::new(window, cx)).into(), "Submit a story".into()),
            Route::Settings => (Current::Other, cx.new(|cx| SettingsView::new(window, cx)).into(), "Settings".into()),
        }
    }
}
