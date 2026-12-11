//! Site stats on the Domain page, from the stories loaded so far (Newest
//! or Popular): their median points, comments per story, how many reached
//! 100 points, the top one, who posts the site most, and how long its
//! articles usually take to read (see `state::site_time`).

use std::collections::HashMap;

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};
use hn_api::{Item, ItemId};

use crate::state::{AppState, Route};
use crate::theme::Palette;
use crate::ui::reach::Reach as _;
use crate::util::format;

/// Points that count as a hit.
const HIT: i64 = 100;

#[derive(Debug, PartialEq)]
pub struct Stats {
    pub stories: usize,
    pub median: i64,
    pub comments: i64,
    /// Stories with at least [`HIT`] points, in percent.
    pub hits: usize,
    pub top: Option<(ItemId, String, i64)>,
    /// The most frequent posters with how many stories, at most three.
    pub posters: Vec<(String, usize)>,
}

impl Stats {
    pub fn of(items: &[Item]) -> Option<Self> {
        let stories: Vec<&Item> = items.iter().filter(|i| i.is_visible()).collect();
        let n = stories.len();
        if n < 2 {
            return None;
        }
        let mut points: Vec<i64> = stories.iter().map(|i| i.score).collect();
        points.sort_unstable();
        let median = if n % 2 == 1 { points[n / 2] } else { (points[n / 2 - 1] + points[n / 2]) / 2 };
        let comments = stories.iter().map(|i| i.descendants).sum::<i64>() / n as i64;
        let hits = stories.iter().filter(|i| i.score >= HIT).count() * 100 / n;
        let top = stories.iter().max_by_key(|i| (i.score, std::cmp::Reverse(i.id))).map(|i| (i.id, i.title().to_string(), i.score));
        let mut by: HashMap<&str, usize> = HashMap::new();
        for story in &stories {
            *by.entry(story.author()).or_default() += 1;
        }
        let mut posters: Vec<(String, usize)> = by.into_iter().filter(|&(_, c)| c > 1).map(|(name, c)| (name.to_string(), c)).collect();
        posters.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        posters.truncate(3);
        Some(Self { stories: n, median, comments, hits, top, posters })
    }
}

fn tile(label: &'static str, value: impl Into<SharedString>, p: &Palette) -> gpui_kit::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .px(px(14.))
        .py(px(10.))
        .rounded(px(12.))
        .bg(p.surface)
        .border_1()
        .border_color(p.border)
        .child(div().text_xs().text_color(p.subtle).child(label))
        .child(div().text_lg().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(value.into()))
}

/// The strip of stats for the stories `ids`, once two or more have loaded;
/// `more` when the site has stories not loaded yet.
pub fn strip(ids: &[ItemId], more: bool, p: &Palette, cx: &App) -> Option<AnyElement> {
    let items = AppState::items(cx).read(cx).many(ids);
    let stats = Stats::of(&items)?;
    let mut row = div()
        .flex()
        .flex_wrap()
        .gap(px(8.))
        .child(tile("Median points", format::compact(stats.median), p))
        .child(tile("Comments a story", format::compact(stats.comments), p))
        .child(tile("Reached 100 points", format!("{}%", stats.hits), p));
    if let Some((id, title, score)) = stats.top {
        let top = tile("Top story", format!("{} points", format::compact(score)), p)
            .id("domain-top-story")
            .max_w(px(320.))
            .cursor_pointer()
            .reach(format!("Top story: {title}"), p)
            .hover(|el| el.bg(p.surface_hover))
            .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
            .child(div().truncate().text_xs().text_color(p.muted).child(title));
        row = row.child(top);
    }
    if !stats.posters.is_empty() {
        let names = stats.posters.iter().map(|(name, n)| format!("{name} ({n})")).collect::<Vec<_>>().join(", ");
        row = row.child(tile("Posts it most", names, p));
    }
    if let Some((minutes, n)) = items.first().and_then(|i| i.domain()).and_then(|site| crate::state::site_time::typical(&site, cx)) {
        let tip = format!("The middle of the {n} articles from here you've seen measured");
        row = row.child(tile("Typical read", format!("{minutes} min"), p).id("domain-typical-read").tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx)));
    }
    let note = match more {
        true => format!("From the {} stories shown. Show more to count more.", stats.stories),
        false => format!("From all {} stories.", stats.stories),
    };
    Some(div().flex().flex_col().gap(px(6.)).child(row).child(div().text_xs().text_color(p.subtle).child(note)).into_any_element())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(id: u64, by: &str, score: i64, comments: i64) -> Item {
        Item { id, by: Some(by.into()), title: Some(format!("Story {id}")), score, descendants: comments, ..Item::default() }
    }

    #[test]
    fn counts_the_loaded_stories() {
        let items = [story(1, "ana", 10, 4), story(2, "ana", 300, 120), story(3, "bo", 40, 20), story(4, "cy", 150, 16)];
        let stats = Stats::of(&items).expect("stats");
        assert_eq!((stats.stories, stats.median, stats.comments, stats.hits), (4, 95, 40, 50));
        assert_eq!(stats.top, Some((2, "Story 2".to_string(), 300)));
        assert_eq!(stats.posters, [("ana".to_string(), 2)]);
    }

    #[test]
    fn one_story_is_not_enough() {
        assert_eq!(Stats::of(&[story(1, "ana", 10, 4)]), None);
    }
}
