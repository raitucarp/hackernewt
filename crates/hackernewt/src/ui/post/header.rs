//! `Name @handle · 3h · domain`, the copyable `#id`, and a badge for the
//! item kind.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, div, px};
use hn_api::{Item, ItemKind};

use crate::theme::Palette;
use crate::ui::chip::{Chip, Tone};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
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
        .reach("Copy ID", p)
        .hover(|el| el.bg(p.surface_hover).text_color(p.text))
        .tooltip(|window, cx| Tooltip::new("Copy ID").build(window, cx))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            crate::ui::item_menu::copy(id.to_string(), &format!("ID {id}"), window, cx);
        })
        .child(format!("#{id}"))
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
    /// Its text changed since HackerNewt first saw it.
    pub edited: bool,
    /// The last comment you could have read before your last visit.
    pub here: bool,
    /// Minutes to read its article, when known (see `state::reading_time`).
    pub reading: Option<usize>,
    /// Otherwise what its site's articles usually take: (minutes, site, articles).
    pub typical: Option<(usize, String, usize)>,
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

/// **Edited**: clicking it shows what changed.
fn edited_tag(id: hn_api::ItemId, key: &SharedString) -> impl IntoElement {
    div()
        .id(SharedString::from(format!("{key}-edited")))
        .flex_none()
        .cursor_pointer()
        .tooltip(|window, cx| Tooltip::new("Edited since HackerNewt first saw it: click to see what changed").build(window, cx))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            crate::ui::edit_diff::open(id, window, cx);
        })
        .child(Chip::new("Edited", Tone::Violet).icon(AppIcon::Pencil))
}

/// "6 min read", with a clock and a tooltip saying where it comes from.
/// "≈ 7 min", what the site's articles usually take.
fn typical_tag((minutes, site, n): (usize, String, usize), key: &SharedString, p: &Palette) -> impl IntoElement {
    let tip = format!("Typical for {site}: about {minutes} min, the middle of the {n} articles you've seen measured there");
    div()
        .id(SharedString::from(format!("{key}-typical")))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .text_color(p.subtle)
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .child(glyph(AppIcon::Clock, 12., p.subtle))
        .child(format!("≈ {minutes} min"))
}

fn reading_tag(minutes: usize, key: &SharedString, p: &Palette) -> impl IntoElement {
    div()
        .id(SharedString::from(format!("{key}-reading")))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .text_color(p.subtle)
        .tooltip(|window, cx| Tooltip::new("About how long the article takes to read, at 230 words a minute").build(window, cx))
        .child(glyph(AppIcon::Clock, 12., p.subtle))
        .child(crate::state::reading_time::label(minutes))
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
        .child(crate::ui::ago::ago(SharedString::from(format!("{key}-time")), item.time).text_color(p.subtle))
        .when_some(item.domain(), |el, domain| el.child(div().text_color(p.subtle).child("·")).child(crate::ui::domain::link(format!("{key}-domain"), domain, p)))
        .when_some(marks.reading, |el, minutes| el.child(div().text_color(p.subtle).child("·")).child(reading_tag(minutes, key, p)))
        .when_some(marks.typical, |el, typical| el.child(div().text_color(p.subtle).child("·")).child(typical_tag(typical, key, p)))
        .child(div().flex_1())
        .children(super::heated::tag(item, key))
        .when(marks.edited, |el| el.child(edited_tag(item.id, key)))
        .when(marks.fresh, |el| el.child(Chip::new("New", Tone::Accent)))
        .when(marks.here, |el| el.child(Chip::new("You were here", Tone::Violet).icon(AppIcon::Pin)))
        .when_some(marks.highlight, |el, why| el.child(highlight_tag(why, key)))
        .child(id_label(item.id, key, p))
        .when_some(kind_badge(item), |el, chip| el.child(chip))
        .into_any_element()
}
