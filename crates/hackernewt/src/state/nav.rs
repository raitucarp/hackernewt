//! What the center panel shows, with back navigation.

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
    /// The form to submit a story.
    Submit,
    Settings,
}

pub struct Navigator {
    stack: Vec<Route>,
}

impl Default for Navigator {
    fn default() -> Self {
        Self { stack: vec![Route::Feed(StoryList::Top)] }
    }
}

impl Navigator {
    pub fn current(&self) -> &Route {
        self.stack.last().expect("stack never empty")
    }

    pub fn can_go_back(&self) -> bool {
        self.stack.len() > 1
    }

    pub fn push(&mut self, route: Route, cx: &mut Context<Self>) {
        if self.current() == &route {
            return;
        }
        // Feeds, Rising, Saved, Watching, Inbox and Following are roots: going to one resets the history.
        if matches!(route, Route::Feed(_) | Route::Rising | Route::Saved(_) | Route::Watching | Route::History | Route::Inbox | Route::Following) {
            self.stack.clear();
        }
        self.stack.push(route);
        cx.notify();
    }

    pub fn back(&mut self, cx: &mut Context<Self>) {
        if self.can_go_back() {
            self.stack.pop();
            cx.notify();
        }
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
