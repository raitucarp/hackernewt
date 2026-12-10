//! `Name @handle · 3h · domain`, the copyable `#id`, and a badge for the
//! item kind.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, div, px};
use hn_api::{Item, ItemKind};

use crate::state::{AppState, Route};
use crate::theme::Palette;
use crate::ui::chip::{Chip, Tone};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::user_name::UserName;

/// Badge for Ask/Show/Launch HN, jobs and polls.
fn kind_badge(item: &Item) -> Option<Chip> {
    let title = item.title();
    Some(match item.kind {
        ItemKind::Job => Chip::new("Job", Tone::Lagoon),
        ItemKind::Poll => Chip::new("Poll", Tone::Violet),
        _ if title.starts_with("Ask HN") => Chip::new("Ask HN", Tone::Amber),
        _ if title.starts_with("Show HN") => Chip::new("Show HN", Tone::Rose),
        _ if title.starts_with("Launch HN") => Chip::new("Launch HN", Tone::Accent),
        _ => return None,
    })
}

/// `#12345`: the item's id; click to copy it.
fn id_label(id: hn_api::ItemId, key: &SharedString, p: &Palette) -> impl IntoElement {
    div()
        .id(SharedString::from(format!("{key}-id")))
        .flex_none()
        .px(px(5.))
        .rounded(px(5.))
        .text_xs()
        .text_color(p.subtle)
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover).text_color(p.text))
        .tooltip(|window, cx| Tooltip::new("Copy ID").build(window, cx))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            crate::ui::item_menu::copy(id.to_string(), &format!("ID {id}"), window, cx);
        })
        .child(format!("#{id}"))
}

/// The story's site; click for every story HN has from it.
fn domain_link(domain: String, key: &SharedString, p: &Palette) -> impl IntoElement {
    let tip: SharedString = format!("More from {domain}").into();
    let go = domain.clone();
    div()
        .id(SharedString::from(format!("{key}-domain")))
        .min_w_0()
        .truncate()
        .text_color(p.muted)
        .cursor_pointer()
        .hover(|el| el.underline())
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            AppState::go(Route::Domain(go.clone()), cx);
        })
        .child(domain)
}

/// What sets this post apart for you.
pub struct Marks {
    /// You follow its author: their name is tinted, with a small tick.
    pub followed: bool,
    /// A post from someone you follow that you hadn't seen.
    pub fresh: bool,
    /// Matches one of your highlights: the word, site or `@name`.
    pub highlight: Option<String>,
    /// Posted by the person who posted the thread's story.
    pub op: bool,
}

/// A small tick after the name of someone you follow.
fn followed_tick(author: &str, key: &SharedString, p: &Palette) -> impl IntoElement {
    let tip: SharedString = format!("You follow {author}").into();
    div().id(SharedString::from(format!("{key}-followed"))).flex_none().tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx)).child(glyph(
        AppIcon::UserCheck,
        13.,
        p.ember,
    ))
}

/// The amber bar down the left of a highlighted post; its parent must be
/// `relative`.
pub fn highlight_edge(p: &Palette) -> gpui_kit::Div {
    div().absolute().left_0().top(px(10.)).bottom(px(10.)).w(px(3.)).rounded_full().bg(p.amber)
}

/// **OP**: the thread's own poster, so their answers stand out.
fn op_tag(key: &SharedString) -> impl IntoElement {
    div()
        .id(SharedString::from(format!("{key}-op")))
        .flex_none()
        .tooltip(|window, cx| Tooltip::new("Original poster: posted the story this thread is about").build(window, cx))
        .child(Chip::new("OP", Tone::Lagoon))
}

/// The highlight that matched, with a tooltip saying so.
fn highlight_tag(why: String, key: &SharedString) -> impl IntoElement {
    let tip: SharedString = format!("Highlighted: matches {why}").into();
    div()
        .id(SharedString::from(format!("{key}-highlight")))
        .flex_none()
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .child(Chip::new(why, Tone::Amber).icon(AppIcon::Sparkles))
}

pub fn header(item: &Item, key: &SharedString, marks: Marks, p: &Palette) -> AnyElement {
    let author = item.author().to_string();
    let full_time: SharedString = time::full(item.time).into();
    let go_author = author.clone();
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .min_w_0()
        .text_sm()
        .child(UserName::new(format!("{key}-author"), author.clone()).weight(gpui_kit::FontWeight::BOLD).color(if marks.followed { p.ember } else { p.text }))
        .when(marks.followed, |el| el.child(followed_tick(&author, key, p)))
        .when(marks.op, |el| el.child(op_tag(key)))
        .child(UserName::new(format!("{key}-handle"), author.clone()).label(format!("@{author}")).color(p.subtle))
        .child(div().text_color(p.subtle).child("·"))
        .child(
            div()
                .id(SharedString::from(format!("{key}-time")))
                .flex_none()
                .text_color(p.subtle)
                .tooltip(move |window, cx| Tooltip::new(full_time.clone()).build(window, cx))
                .child(time::ago(item.time)),
        )
        .when_some(item.domain(), |el, domain| el.child(div().text_color(p.subtle).child("·")).child(domain_link(domain, key, p)))
        .child(div().flex_1())
        .when(marks.fresh, |el| el.child(Chip::new("New", Tone::Accent)))
        .when_some(marks.highlight, |el, why| el.child(highlight_tag(why, key)))
        .child(id_label(item.id, key, p))
        .when_some(kind_badge(item), |el, chip| el.child(chip))
        .into_any_element()
}
