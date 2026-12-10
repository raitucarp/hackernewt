//! Post bodies, drawn as GitHub-flavoured Markdown (see `util::markdown`),
//! with a "Show more" clamp for long text. Links show a preview while the
//! pointer rests on them; Hacker News links open inside the app.

use gpui_kit::component::text::{MarkdownExtensions, TextView};
use gpui_kit::prelude::*;
use gpui_kit::{App, ElementId, SharedString, StyleRefinement, Window, div, px};

use crate::theme::Palette;
use crate::ui::link_hover::LinkHover;
use crate::ui::reach::Reach as _;
use crate::util::{html_cache, links};

/// Characters above which a clamped body gets a "Show more" toggle.
const LONG_TEXT: usize = 420;

/// A Markdown body: quotes as soft tinted blocks, raw HTML shown as typed,
/// link previews on hover.
pub fn markdown_view(id: impl Into<ElementId>, markdown: SharedString, p: &Palette) -> TextView {
    let quote = StyleRefinement::default().border_l_0().rounded(px(10.)).bg(p.surface_sunken).px(px(12.)).py(px(8.));
    TextView::markdown(id, markdown)
        .markdown_extensions(MarkdownExtensions::default().raw_html(false))
        .blockquote_style(quote)
        .link_tooltip(|url, _, cx| LinkHover::view(url, cx))
        .on_link_click(|url, _, _, cx| {
            cx.stop_propagation();
            links::follow(url, cx);
        })
}

#[derive(IntoElement)]
pub struct RichText {
    id: SharedString,
    markdown: SharedString,
    long: bool,
    clamp: Option<usize>,
}

impl RichText {
    pub fn new(id: impl Into<SharedString>, raw_html: &str) -> Self {
        let prepared = html_cache::prepared(raw_html);
        Self { id: id.into(), long: prepared.chars > LONG_TEXT, markdown: prepared.markdown, clamp: Some(6) }
    }

    /// Clamp to `lines` until expanded; `None` always shows everything.
    pub fn clamp(mut self, lines: Option<usize>) -> Self {
        self.clamp = lines;
        self
    }
}

impl RenderOnce for RichText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Palette::get(cx);
        let key = ElementId::Name(format!("{}-expanded", self.id).into());
        let expanded = window.use_keyed_state(key, cx, |_, _| false);
        let is_open = *expanded.read(cx);
        let clamp = self.clamp.filter(|_| self.long && !is_open);
        let toggle = self.long && self.clamp.is_some();
        let family = crate::theme::typography::Typography::get(cx).reading_family();
        div()
            .when_some(family, |el, family| el.font_family(family))
            .flex()
            .flex_col()
            .gap(px(4.))
            .text_color(p.text)
            .line_height(gpui_kit::relative(1.5))
            .child(markdown_view(self.id.clone(), self.markdown, &p).when_some(clamp, |view, lines| view.max_lines(lines)))
            .when(toggle, |el| {
                el.child(
                    div()
                        .id(SharedString::from(format!("{}-toggle", self.id)))
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(p.ember)
                        .cursor_pointer()
                        .reach("Show more or less", &p)
                        .hover(|el| el.text_color(p.amber))
                        .child(if is_open { "Show less" } else { "Show more" })
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            expanded.update(cx, |open, cx| {
                                *open = !*open;
                                cx.notify();
                            });
                        }),
                )
            })
    }
}
