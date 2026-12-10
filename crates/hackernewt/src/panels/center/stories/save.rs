//! Making and changing feeds of your own: the funnel in a feed's header
//! saves it, narrowed to some words and its minimum points, as a row in
//! the left panel; the feed's own page can change its words, rename it or
//! remove it.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Window, div, px};
use hn_api::StoryList;

use crate::state::custom_feeds::{self, Feed};
use crate::state::{AppState, Route};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::name_prompt;
use crate::ui::pill::{icon_pill, pill};

const WORDS_HINT: &str = "rust, sqlite, wasm (or * for every story)";

/// What was typed as words; `*` is every story.
fn typed(text: &str) -> Vec<String> {
    custom_feeds::words(text).into_iter().filter(|w| w != "*").collect()
}

/// The header button that saves `list` as a feed of your own.
pub fn save_button(list: StoryList, min_points: i64, p: &Palette) -> AnyElement {
    icon_pill("feed-save-custom", AppIcon::Funnel, "Save as a feed of your own…", p)
        .on_click(move |_, window, cx| {
            let title = format!("A feed of {} stories matching…", list.label());
            name_prompt::ask(
                title,
                "",
                WORDS_HINT,
                "Save feed",
                move |text, _, cx| {
                    let words = typed(&text);
                    let name = custom_feeds::suggested_name(list, &words, min_points);
                    let id = custom_feeds::create(&name, list, words, min_points, cx);
                    AppState::go(Route::Custom(id), cx);
                },
                window,
                cx,
            )
        })
        .into_any_element()
}

fn edit_words(feed: &Feed, window: &mut Window, cx: &mut App) {
    let id = feed.id.clone();
    let now = if feed.words.is_empty() { "*".to_string() } else { feed.words.join(", ") };
    name_prompt::ask(format!("Words for {}", feed.name), &now, WORDS_HINT, "Save", move |text, _, cx| custom_feeds::edit(&id, cx, |f| f.words = typed(&text)), window, cx);
}

fn rename(feed: &Feed, window: &mut Window, cx: &mut App) {
    let id = feed.id.clone();
    name_prompt::ask("Rename feed", &feed.name, "Feed name", "Rename", move |name, _, cx| custom_feeds::edit(&id, cx, |f| f.name = name.trim().to_string()), window, cx);
}

/// The buttons on a feed's own page.
pub fn page_actions(id: &str, p: &Palette, cx: &App) -> AnyElement {
    let Some(feed) = custom_feeds::get(id, cx) else { return div().into_any_element() };
    let (a, b, c) = (feed.clone(), feed.clone(), feed.id.clone());
    div()
        .flex()
        .gap(px(8.))
        .child(pill("my-feed-words", "Words…", AppIcon::Pencil, false, p).on_click(move |_, window, cx| edit_words(&a, window, cx)))
        .child(pill("my-feed-rename", "Rename…", AppIcon::Type, false, p).on_click(move |_, window, cx| rename(&b, window, cx)))
        .child(super::rss::button(&feed, p))
        .child(pill("my-feed-remove", "Remove", AppIcon::Close, false, p).on_click(move |_, window, cx| crate::panels::left::remove_feed(&c, window, cx)))
        .into_any_element()
}
