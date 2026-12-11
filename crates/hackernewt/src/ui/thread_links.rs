//! Every link shared in a thread's comments, in one list: from the
//! thread's "At a glance" dialog, or "Links in this thread…" in a story's
//! right-click menu. A link opens in your browser (or in the app, for
//! Hacker News); "Comment" opens the comment that first shared it.

use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, SharedString, Window, div, px};
use hn_api::ItemId;

use crate::panels::center::thread_tree;
use crate::state::{AppState, Route};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;
use crate::util::thread_stats::{self, Shared};

fn host(url: &str) -> String {
    url::Url::parse(url).ok().and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string())).unwrap_or_default()
}

fn row(ix: usize, link: &Shared, p: &Palette) -> impl IntoElement {
    let (url, id) = (link.url.clone(), link.id);
    let who = if link.times > 1 { format!("{} and {} more", link.by, link.times - 1) } else { link.by.clone() };
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(10.))
        .hover(|el| el.bg(p.surface_hover))
        .child(glyph(AppIcon::Link, 13., p.lagoon))
        .child(
            div()
                .id(SharedString::from(format!("thread-link-{ix}")))
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .cursor_pointer()
                .reach(url.clone(), p)
                .on_click(move |_, _, cx| crate::util::links::follow(&url, cx))
                .child(div().text_sm().text_color(p.text).child(host(&link.url)))
                .child(div().truncate().text_xs().text_color(p.subtle).child(link.url.clone())),
        )
        .child(div().text_xs().text_color(p.muted).child(who))
        .child(pill(SharedString::from(format!("thread-link-comment-{ix}")), "Comment", AppIcon::Comment, false, p).on_click(move |_, window, cx| {
            window.close_all_dialogs(cx);
            AppState::go(Route::Item(id), cx);
        }))
}

/// Open the list for `story`'s thread.
pub fn open(story: ItemId, window: &mut Window, cx: &mut App) {
    let Some(title) = AppState::items(cx).read(cx).get(story).map(|i| i.title().to_string()) else { return };
    window.open_dialog(cx, move |dialog, _, cx| {
        let p = *Palette::get(cx);
        let store = AppState::items(cx).read(cx);
        let Some(root) = store.get(story) else { return dialog };
        let (found, missing) = thread_tree::walk(store, root);
        let links = thread_stats::links(&found);
        let line = match (links.len(), missing.len()) {
            (0, 0) => "Nobody has shared a link here yet.".to_string(),
            (n, 0) => format!("{n} {} shared in {} comments", crate::util::format::noun(n, "link", "links"), found.len()),
            (n, more) => format!("{n} so far · {more} comments still to load"),
        };
        dialog.title(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(format!("Links in “{title}”"))).w(px(640.)).child(
            div()
                .id("thread-links")
                .max_h(px(520.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().pb(px(6.)).text_sm().text_color(p.muted).child(line))
                .children(links.iter().enumerate().map(|(ix, l)| row(ix, l, &p))),
        )
    });
}
