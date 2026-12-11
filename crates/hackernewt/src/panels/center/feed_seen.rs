//! Stories seen in another feed: each story belongs, for this session, to
//! the first feed that showed it. With "Only new to this feed" on
//! (Settings → Data → Reading), a feed leaves out the stories another
//! feed showed you first, so Best doesn't repeat what you just skimmed in
//! Top. The selected story stays.

use std::cell::RefCell;
use std::collections::HashMap;

use gpui_kit::App;
use hn_api::{Item, ItemId, StoryList};

use super::feed::FeedView;
use crate::state::prefs;

thread_local! {
    static FIRST: RefCell<HashMap<ItemId, StoryList>> = RefCell::new(HashMap::new());
}

/// The feed that showed `id` first, noting `list` if none has.
fn first(id: ItemId, list: StoryList) -> StoryList {
    FIRST.with(|first| *first.borrow_mut().entry(id).or_insert(list))
}

/// Whether `item` came first in another feed and is left out here.
pub(super) fn elsewhere(view: &FeedView, item: &Item, cx: &App) -> bool {
    let shown_first = first(item.id, view.kind);
    prefs::get(cx).hide_seen && shown_first != view.kind && view.selected != Some(item.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_story_belongs_to_the_first_feed_that_showed_it() {
        assert_eq!(first(1, StoryList::Top), StoryList::Top);
        assert_eq!(first(1, StoryList::Best), StoryList::Top);
        assert_eq!(first(2, StoryList::Best), StoryList::Best);
    }
}
