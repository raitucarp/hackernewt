//! What the feed draws: one virtualized row per story (plus the pager) and
//! a pinned header for the story being read. The live status and the
//! "rankings updated" pill sit in the center header (see `feed_header`).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, List, div, px};
use hn_api::Item;

use super::boards::{self, Board};
use super::feed::{FeedView, PER_PAGE};
use super::feed_story::{Layout, story_block};
use super::reply_chain::chains;
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::offline_note;
use crate::ui::pager::Pager;
use crate::ui::reach::Reach as _;
use crate::ui::scrollbar;
use crate::ui::skeleton::PostSkeleton;
use crate::util::format;

pub fn row(view: &mut FeedView, ix: usize, cx: &mut Context<FeedView>) -> AnyElement {
    let p = *Palette::get(cx);
    let page = view.page_ids();
    let Some(&id) = page.get(ix) else {
        return Pager::new(view.pages(), view.page, cx.listener(|this, page: &usize, _, cx| this.set_page(*page, cx))).into_any_element();
    };
    let prefs = crate::state::prefs::get(cx);
    let (count, depth) = (prefs.comments_per_story, prefs.chain_depth);
    let layout = Layout { columns: prefs.columns, width: view.width.get(), previews: prefs.link_previews, heights: view.heights.clone() };
    if let Some(board) = Board::of(view.kind) {
        return board_row(view, board, ix, id, cx);
    }
    let store = AppState::items(cx).read(cx);
    let block = match store.get(id) {
        Some(story) if prefs.compact_feed && crate::state::filters::shows(story, cx) && !super::feed_read::hides(view, story, cx) => {
            crate::state::site_passes::shown(story);
            super::feed_compact::line(story, view.page * PER_PAGE + ix + 1, view.selected == Some(id), &p, cx)
        }
        Some(story) if crate::state::filters::shows(story, cx) && !super::feed_read::hides(view, story, cx) => {
            crate::state::site_passes::shown(story);
            story_block(story.clone(), chains(store, story, count, depth), view.selected == Some(id), layout, &p)
        }
        Some(_) => div().h(px(1.)).into_any_element(),
        None => PostSkeleton::new(3).into_any_element(),
    };
    let hidden = if ix == 0 { super::feed_hidden::note(view, &p, cx) } else { None };
    div().w_full().children(hidden).child(block).into_any_element()
}

/// Ask, Show and Jobs: a board entry, with the board's title above the
/// first one.
fn board_row(view: &FeedView, board: Board, ix: usize, id: hn_api::ItemId, cx: &mut Context<FeedView>) -> AnyElement {
    let p = *Palette::get(cx);
    let item = AppState::items(cx).read(cx).get(id).cloned();
    let entry = match item {
        Some(item) if crate::state::filters::shows(&item, cx) && !super::feed_read::hides(view, &item, cx) => {
            boards::entry(board, &item, view.page * PER_PAGE + ix + 1, view.selected == Some(id), cx)
        }
        Some(_) => div().h(px(1.)).into_any_element(),
        None => PostSkeleton::new(2).into_any_element(),
    };
    let hidden = if ix == 0 { super::feed_hidden::note(view, &p, cx) } else { None };
    div().w_full().when(ix == 0, |el| el.child(boards::intro(board, view.ids.len(), &p))).children(hidden).child(entry).into_any_element()
}

/// The story being read, pinned while its comments scroll by.
fn sticky_bar(story: Item, ix: usize, p: &Palette, cx: &mut Context<FeedView>) -> AnyElement {
    let id = story.id;
    let meta =
        format!("{} points · {} comments{}", format::compact(story.score), format::compact(story.descendants), story.domain().map(|d| format!(" · {d}")).unwrap_or_default());
    div()
        .id("feed-sticky")
        // Clicks stop here instead of reaching the cards scrolling beneath.
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(18.))
        .py(px(12.))
        .bg(gradient::panel(p, 180.))
        .border_b_1()
        .border_color(p.border)
        .shadow(gradient::elevation(p))
        .cursor_pointer()
        .reach(story.title.clone().unwrap_or_default(), p)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.scroll_to_story(ix);
            cx.notify();
        }))
        .child(glyph(AppIcon::Thread, 18., p.ember))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().truncate().text_base().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(story.title().to_string()))
                .child(div().truncate().text_sm().text_color(p.muted).child(meta)),
        )
        .child(
            div()
                .id("feed-sticky-open")
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(12.))
                .h(px(32.))
                .rounded_full()
                .text_sm()
                .text_color(p.text)
                .bg(p.surface_hover)
                .hover(|el| el.bg(gradient::with_alpha(p.ember, 0.2)))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    AppState::go(Route::Item(id), cx);
                })
                .child(glyph(AppIcon::Thread, 14., p.ember))
                .child("Open thread"),
        )
        .into_any_element()
}

pub fn frame(view: &FeedView, rows: List, p: &Palette, cx: &mut Context<FeedView>) -> gpui_kit::Div {
    let sticky = view.sticky.and_then(|id| {
        let ix = view.page_ids().iter().position(|i| *i == id)?;
        Some((AppState::items(cx).read(cx).get(id)?.clone(), ix))
    });
    div()
        .size_full()
        .relative()
        .child(view.width.probe(cx.weak_entity(), |this, _| this.rows.remeasure_items(0..this.rows.item_count())))
        .map(|el| match (view.ids.is_empty(), offline_note::offline(cx)) {
            (true, true) => el.child(offline_note::note(view.kind.label(), p)),
            (true, false) => el.children((0..6).map(|_| PostSkeleton::new(3))),
            (false, _) => el.child(rows),
        })
        // Under the pinned bar, so it never takes its clicks.
        .when(!view.ids.is_empty(), |el| el.child(scrollbar::overlay("feed-scrollbar", &view.rows)))
        .when_some(sticky, |el, (story, ix)| el.child(sticky_bar(story, ix, p, cx)))
}
