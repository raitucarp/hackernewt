//! What the center panel shows, with back and forward navigation.

use gpui_kit::Context;
use hn_api::{ItemId, StoryList};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Feed(StoryList),
    Item(ItemId),
    User(String),
    /// Stories from one site, e.g. `github.com`.
    Domain(String),
    /// Bookmarks: every one, or one collection's.
    Saved(Option<String>),
    /// Replies to the watched user's posts.
    Inbox,
    /// Profiles that changed lately, as cards.
    Profiles,
    /// Stories and comments as they are posted.
    Live,
    /// Recent posts by the people you follow.
    Following,
    /// Stories that gained the most points in the last hour.
    Rising,
    /// The stories you watch, with their unread comments.
    Watching,
    /// The stories you've read, latest first.
    History,
    /// Passages you kept from comments and articles.
    Highlights,
    /// The day's top stories you haven't opened.
    Digest,
    /// A feed of your own, by id (see `custom_feeds`).
    Custom(String),
    /// The front page of a day gone by.
    Past(jiff::civil::Date),
    /// This month's Who is hiring postings.
    Hiring,
    /// The form to submit a story.
    Submit,
    Settings,
}

pub struct Navigator {
    stack: Vec<Route>,
    /// Pages left with Back, nearest first, for Forward.
    ahead: Vec<Route>,
    /// The last move was Back or Forward: the page shown before may return
    /// as it was left (scroll and selection).
    returning: bool,
}

impl Default for Navigator {
    fn default() -> Self {
        Self { stack: vec![Route::Feed(StoryList::Top)], ahead: Vec::new(), returning: false }
    }
}

impl Navigator {
    pub fn current(&self) -> &Route {
        self.stack.last().expect("stack never empty")
    }

    pub fn can_go_back(&self) -> bool {
        self.stack.len() > 1
    }

    pub fn can_go_forward(&self) -> bool {
        !self.ahead.is_empty()
    }

    /// Whether this page was reached with Back or Forward.
    pub fn returning(&self) -> bool {
        self.returning
    }

    pub fn push(&mut self, route: Route, cx: &mut Context<Self>) {
        if self.current() == &route {
            return;
        }
        // Split view: a thread opened beside a list takes the place of the
        // one shown there, so Back closes the side and returns to the list.
        if super::prefs::get(cx).split_view && self.stack.len() == 2 && matches!((self.current(), &route), (Route::Item(_), Route::Item(_))) {
            self.stack.pop();
        }
        // Feeds, Rising, Saved, Watching, Inbox and Following are roots: going to one resets the history.
        if matches!(
            route,
            Route::Feed(_)
                | Route::Rising
                | Route::Digest
                | Route::Custom(_)
                | Route::Saved(_)
                | Route::Watching
                | Route::History
                | Route::Highlights
                | Route::Inbox
                | Route::Following
                | Route::Past(_)
                | Route::Hiring
        ) {
            self.stack.clear();
        }
        self.stack.push(route);
        self.ahead.clear();
        self.returning = false;
        cx.notify();
    }

    pub fn back(&mut self, cx: &mut Context<Self>) {
        if self.can_go_back() {
            let left = self.stack.pop().expect("more than one page");
            self.ahead.push(left);
            self.returning = true;
            cx.notify();
        }
    }

    pub fn forward(&mut self, cx: &mut Context<Self>) {
        if let Some(route) = self.ahead.pop() {
            self.stack.push(route);
            self.returning = true;
            cx.notify();
        }
    }

    /// Go to `route` as a return visit: a page kept for it is shown as it
    /// was left (thread tabs use this).
    pub fn revisit(&mut self, route: Route, cx: &mut Context<Self>) {
        if self.current() == &route {
            return;
        }
        self.push(route, cx);
        self.returning = true;
    }

    /// Put `route` in the current page's place, keeping the history before it.
    pub fn replace(&mut self, route: Route, cx: &mut Context<Self>) {
        if self.can_go_back() {
            self.stack.pop();
        }
        self.push(route, cx);
    }

    /// Where the current history started.
    pub fn root(&self) -> &Route {
        self.stack.first().expect("stack never empty")
    }
}
