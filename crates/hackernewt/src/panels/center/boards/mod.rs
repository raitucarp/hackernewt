//! Ask, Show and Jobs as boards of their own instead of the story feed:
//! questions with their votes and answers (a Q&A site), launches with a
//! logo and an upvote box (a launch board), and openings with the company,
//! role and where you would work (a job board). The feed's live ranking,
//! pages, keyboard selection and pinned header stay the same.

mod ask;
mod jobs;
mod show;
mod title;

use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, SharedString, div, px};
use hn_api::{Item, StoryList};

use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::avatar::face;
use crate::ui::banner::banner;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::link_preview::site_icon;
use crate::util::{format, time};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Board {
    Ask,
    Show,
    Jobs,
}

impl Board {
    pub fn of(kind: StoryList) -> Option<Self> {
        match kind {
            StoryList::Ask => Some(Board::Ask),
            StoryList::Show => Some(Board::Show),
            StoryList::Job => Some(Board::Jobs),
            _ => None,
        }
    }
}

/// One entry of `board`; `rank` counts from 1 across pages.
pub fn entry(board: Board, item: &Item, rank: usize, selected: bool, cx: &mut App) -> AnyElement {
    let p = *crate::theme::Palette::get(cx);
    let body = match board {
        Board::Ask => ask::row(item, &p, cx),
        Board::Show => show::row(item, rank, &p, cx),
        Board::Jobs => jobs::row(item, &p, cx),
    };
    let highlighted = crate::state::filters::highlight(item, cx).is_some();
    shell(item, selected, highlighted, body, &p)
}

/// The board's title over the first entry.
pub fn intro(board: Board, count: usize, p: &Palette) -> Div {
    let (icon, title, line) = match board {
        Board::Ask => (AppIcon::NavAsk, "Questions", "Ask HN as Hacker News ranks it. Votes, answers and replies on the left; ten answers or more fill the box."),
        Board::Show => (AppIcon::Rocket, "Launches", "Show HN: things people built, ranked by the community. Upvote the ones you like."),
        Board::Jobs => (AppIcon::NavJobs, "Startup jobs", "Openings at YC companies, as Hacker News lists them. Apply opens the posting."),
    };
    div()
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(20.))
        .pt(px(18.))
        .pb(px(14.))
        .border_b_1()
        .border_color(p.hairline)
        .child(div().size(px(44.)).flex_none().flex().items_center().justify_center().rounded(px(12.)).bg(gradient::with_alpha(p.ember, 0.12)).child(glyph(icon, 22., p.ember)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().text_xl().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child(title))
                .child(div().text_sm().text_color(p.muted).child(line)),
        )
        .child(div().flex_none().text_sm().text_color(p.subtle).child(format!("{} {}", format::compact(count as i64), format::noun(count, "post", "posts"))))
}

/// A row: hover and keyboard selection, click for the thread, right-click
/// for the item menu.
/// An entry's frame; `highlighted` (one of your highlights) adds an amber edge.
fn shell(item: &Item, selected: bool, highlighted: bool, body: AnyElement, p: &Palette) -> AnyElement {
    let (id, for_menu) = (item.id, item.clone());
    div()
        .id(SharedString::from(format!("board-{id}")))
        .flex()
        .gap(px(16.))
        .px(px(20.))
        .py(px(16.))
        .border_b_1()
        .border_color(p.hairline)
        .when(highlighted, |el| el.relative().child(crate::ui::post::header::highlight_edge(p)))
        .cursor_pointer()
        .map(|el| {
            if selected {
                el.bg(gradient::with_alpha(p.ember, 0.07))
            } else {
                el.hover(|el| el.bg(p.surface_hover))
            }
        })
        .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
        .child(body)
        .context_menu(move |menu, window, cx| crate::ui::item_menu::for_item(menu, &for_menu, window, cx))
        .into_any_element()
}

/// `(face) name 8.4k · asked 3h ago`: who posted it, with their karma.
fn byline(item: &Item, verb: &str, p: &Palette, cx: &mut App) -> Div {
    let name: SharedString = item.author().to_string().into();
    AppState::users(cx).update(cx, |users, cx| users.ensure_user(&name, cx));
    let karma = AppState::users(cx).read(cx).user(&name).map(|u| format::compact(u.karma));
    let go = name.to_string();
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .text_xs()
        .child(face(&name, 18., cx))
        .child(
            div()
                .id(SharedString::from(format!("board-by-{}", item.id)))
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(p.text)
                .hover(|el| el.underline())
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    AppState::go(Route::User(go.clone()), cx);
                })
                .child(name.clone()),
        )
        .when_some(karma, |el, k| el.child(div().text_color(p.muted).font_weight(gpui_kit::FontWeight::SEMIBOLD).child(k)))
        .child(div().text_color(p.subtle).child(format!("{verb} {}", since(item.time))))
}

/// `3h ago`, or a date (`Mar 4`) as it is.
fn since(at: i64) -> String {
    let ago = time::ago(at);
    if ago.starts_with(|c: char| c.is_ascii_digit()) && !ago.contains(' ') {
        format!("{ago} ago")
    } else {
        ago
    }
}

const LOGO: f32 = 56.;

/// The site's icon on a quiet tile, or the initial of `name` on a tile
/// patterned from it (a launch's product, a job's company).
fn logo(name: &str, url: Option<&str>, p: &Palette, cx: &mut App) -> Div {
    let icon = url.and_then(|url| {
        let previews = AppState::previews(cx);
        previews.update(cx, |store, cx| store.ensure(url, cx));
        previews.read(cx).card(url).and_then(|card| card.icon.clone())
    });
    let tile = div().size(px(LOGO)).flex_none().rounded(px(14.)).overflow_hidden().border_1().border_color(p.border);
    match icon {
        Some(path) => tile.flex().items_center().justify_center().bg(p.surface_sunken).child(site_icon(Some(path), 30., p)),
        None => {
            let initial: String = name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
            tile.relative()
                .child(banner(name, LOGO, p))
                .child(div().absolute().inset_0().flex().items_center().justify_center().text_xl().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child(initial))
        }
    }
}
