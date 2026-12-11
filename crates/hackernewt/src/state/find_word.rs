//! A word to find in a thread, asked for from elsewhere: a word in At a
//! glance opens its thread (if it isn't on screen) and the thread opens
//! its find bar with the word in it (see `panels::center::thread_find`).

use gpui_kit::{App, Global};
use hn_api::ItemId;

use super::{AppState, Route};

#[derive(Default)]
struct Wanted(Option<(ItemId, String)>);

impl Global for Wanted {}

/// Find `word` in `story`'s thread, opening it if it isn't on screen.
pub fn want(story: ItemId, word: String, cx: &mut App) {
    cx.set_global(Wanted(Some((story, word))));
    if *AppState::nav(cx).read(cx).current() != Route::Item(story) {
        AppState::go(Route::Item(story), cx);
    }
    cx.refresh_windows();
}

/// Whether a word is waiting for `story`'s thread.
pub fn waiting(story: ItemId, cx: &App) -> bool {
    cx.try_global::<Wanted>().and_then(|w| w.0.as_ref()).is_some_and(|(id, _)| *id == story)
}

/// The word waiting, taken.
pub fn take(cx: &mut App) -> Option<String> {
    cx.default_global::<Wanted>().0.take().map(|(_, word)| word)
}
