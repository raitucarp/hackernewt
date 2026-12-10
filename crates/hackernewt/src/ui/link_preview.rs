//! Story link previews in the style of social "large image" cards. Pages
//! that refuse to share metadata still get a compact row with their favicon.

use gpui_kit::prelude::*;
use gpui_kit::{App, ObjectFit, SharedString, Window, div, img, px};

use hn_api::Item;

use crate::state::{AppState, reading};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
use crate::util::html;

#[derive(IntoElement)]
pub struct LinkPreview {
    id: SharedString,
    url: SharedString,
    domain: SharedString,
    story: Option<Item>,
    tile: bool,
}

impl LinkPreview {
    pub fn new(id: impl Into<SharedString>, url: &str, domain: Option<String>) -> Self {
        Self { id: id.into(), url: url.to_string().into(), domain: domain.unwrap_or_default().into(), story: None, tile: false }
    }

    /// Opening the link marks `story` as read.
    pub fn visiting(mut self, story: Item) -> Self {
        self.story = Some(story);
        self
    }

    /// Drawn as a masonry tile beside comment cards: no top margin, and the
    /// same corners, border and surface as the cards.
    pub fn tile(mut self) -> Self {
        self.tile = true;
        self
    }
}

impl RenderOnce for LinkPreview {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Palette::get(cx);
        let store = AppState::previews(cx);
        store.update(cx, |s, cx| s.ensure(&self.url, cx));
        let card = store.read(cx).card(&self.url).cloned();
        let url = self.url.clone();
        let story = self.story.clone();
        let shell = div()
            .id(self.id)
            .when(!self.tile, |el| el.mt(px(10.)))
            .w_full()
            .rounded(px(if self.tile { 16. } else { 14. }))
            .overflow_hidden()
            .border_1()
            .border_color(p.border)
            .map(|el| if self.tile { el.bg(gradient::panel(&p, 160.)) } else { el.bg(p.surface_sunken) })
            .cursor_pointer()
            .reach("Open the link", &p)
            .hover(|el| el.border_color(gradient::with_alpha(p.ember, 0.45)))
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                if let Some(story) = &story {
                    reading::mark_read(story, cx);
                }
                crate::util::browser::open(&url, cx);
            });
        let icon = card.as_ref().and_then(|c| c.icon.clone());
        let domain_row =
            div().flex().items_center().gap(px(6.)).text_xs().text_color(p.muted).child(site_icon(icon, 14., &p)).child(self.domain.clone()).child(div().flex_1()).child(glyph(
                AppIcon::External,
                12.,
                p.subtle,
            ));
        let card = card.filter(|c| !c.preview.is_empty());
        let Some(card) = card else {
            return shell.child(div().px(px(14.)).py(px(10.)).child(domain_row));
        };
        let title = card.preview.title.clone().unwrap_or_default();
        let desc = card.preview.description.as_deref().map(|d| html::excerpt(d, 160));
        shell
            .when_some(card.image, |el, path| {
                el.child(img(path).w_full().max_h(px(260.)).aspect_ratio(1.91).object_fit(ObjectFit::Cover).with_fallback(|| div().into_any_element()))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .px(px(14.))
                    .py(px(10.))
                    .child(domain_row)
                    .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(title))
                    .when_some(desc, |el, d| el.child(div().text_xs().text_color(p.muted).child(d))),
            )
    }
}

/// The site's favicon, or a link glyph when it has none (or won't decode).
pub fn site_icon(path: Option<std::path::PathBuf>, size: f32, p: &Palette) -> gpui_kit::AnyElement {
    let muted = p.muted;
    match path {
        Some(path) => img(path).size(px(size)).rounded(px(size / 4.)).with_fallback(move || glyph(AppIcon::Link, size - 2., muted).into_any_element()).into_any_element(),
        None => glyph(AppIcon::Link, size - 2., muted).into_any_element(),
    }
}
