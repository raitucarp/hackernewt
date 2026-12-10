//! Reading mode in a thread: the story's linked article, read inside the
//! app above the comments. Closed, a slim bar offers it; open (the choice
//! is remembered), the article's text follows the post. Pages that can't
//! be read say so and offer the browser instead.

use gpui_kit::component::Theme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, div, px};
use hn_api::article::{Article, Block};

use super::thread::ThreadView;
use crate::state::articles::{self, Status};
use crate::state::collections;
use crate::state::prefs;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::util::{browser, speech};

impl ThreadView {
    /// R: open reading mode, or close it.
    pub fn toggle_reader(&mut self, cx: &mut Context<Self>) {
        let on = !prefs::get(cx).reader;
        prefs::update(cx, |p| p.reader = on);
        let url = self.item(self.id, cx).and_then(|item| articles::readable(&item).map(str::to_string));
        if let Some(url) = url.filter(|_| on) {
            articles::ensure(&url, true, cx);
        }
    }

    pub(super) fn article_row(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = *Palette::get(cx);
        let Some(url) = self.item(self.id, cx).and_then(|item| articles::readable(&item).map(str::to_string)) else { return div().into_any_element() };
        let toggle = |label: &'static str, icon| pill("reader-toggle", label, icon, false, &p).on_click(cx.listener(|this, _, _, cx| this.toggle_reader(cx)));
        let open_link = {
            let url = url.clone();
            pill("reader-browser", "Open in browser", AppIcon::External, false, &p).on_click(move |_, _, cx| browser::open(&url, cx))
        };
        if !prefs::get(cx).reader {
            let bar = div()
                .flex()
                .items_center()
                .gap(px(10.))
                .mx(px(12.))
                .mb(px(10.))
                .px(px(14.))
                .py(px(8.))
                .rounded(px(12.))
                .bg(p.surface_sunken)
                .border_1()
                .border_color(p.hairline)
                .child(glyph(AppIcon::Type, 15., p.ember))
                .child(div().flex_1().text_sm().text_color(p.muted).child("Read the article here, above the comments"))
                .child(toggle("Read here", AppIcon::Type));
            return bar.into_any_element();
        }
        let (mut listen, mut mark) = (None, None);
        let (head, body): (SharedString, AnyElement) = match articles::status(&url, cx) {
            Some(Status::Ready(article)) => {
                listen = Some(listen_pill(&article, &p, cx));
                mark = Some(highlight_pill(self.id, &article, &p));
                (head_line(&article, collections::contains(self.id, cx)), blocks(&article, &p, cx))
            }
            Some(Status::Failed) => (
                "Couldn't read this page".into(),
                note("Its text couldn't be read here: it may need JavaScript, a sign-in, or not be an article. Open it in your browser instead.", &p),
            ),
            _ => ("Reading the page…".into(), note("Fetching the article's text.", &p)),
        };
        let top = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .pb(px(12.))
            .border_b_1()
            .border_color(p.hairline)
            .child(glyph(AppIcon::Type, 15., p.ember))
            .child(div().flex_1().min_w_0().truncate().text_sm().text_color(p.muted).child(head))
            .children(mark)
            .children(listen)
            .child(open_link)
            .child(toggle("Hide article", AppIcon::Minus));
        let card = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .mx(px(12.))
            .mb(px(12.))
            .p(px(20.))
            .rounded(px(16.))
            .border_1()
            .border_color(p.border)
            .bg(gradient::panel(&p, 160.))
            .child(top)
            .child(div().max_w(px(720.)).child(body));
        card.into_any_element()
    }
}

/// Highlight: pick a passage of the article to keep, with a note.
fn highlight_pill(story: hn_api::ItemId, article: &Article, p: &Palette) -> AnyElement {
    let (text, by, title) = (speech::article_text(article), article.site.clone().unwrap_or_default(), article.title.clone().unwrap_or_default());
    pill("reader-highlight", "Highlight", AppIcon::Highlight, false, p)
        .on_click(move |_, window, cx| {
            let source = crate::ui::highlight_picker::Source { item: story, by: by.clone(), title: title.clone(), text: text.clone(), article: true };
            crate::ui::highlight_picker::open(source, window, cx);
        })
        .into_any_element()
}

/// Listen: read the article aloud with the system's voice; Stop ends it.
fn listen_pill(article: &Article, p: &Palette, cx: &App) -> AnyElement {
    let key = format!("article:{}", article.url);
    if speech::speaking(&key, cx) {
        return pill("reader-listen", "Stop", AppIcon::Close, true, p).on_click(|_, _, cx| speech::stop(cx)).into_any_element();
    }
    let text = speech::article_text(article);
    pill("reader-listen", "Listen", AppIcon::Volume, false, p).on_click(move |_, _, cx| speech::speak(key.clone(), &text, cx)).into_any_element()
}

/// "Site · 6 min read", and "· Kept offline" for a saved story.
fn head_line(article: &Article, kept: bool) -> SharedString {
    let site = article.site.clone().or_else(|| url::Url::parse(&article.url).ok().and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string())));
    let read = format!("{} min read", article.minutes());
    let line = site.map_or(read.clone(), |s| format!("{s} · {read}"));
    if kept { format!("{line} · Kept offline").into() } else { line.into() }
}

fn note(text: &'static str, p: &Palette) -> AnyElement {
    div().text_sm().text_color(p.subtle).child(text).into_any_element()
}

fn blocks(article: &Article, p: &Palette, cx: &App) -> AnyElement {
    let mono = Theme::global(cx).mono_font_family.clone();
    let title = article.title.clone().map(|t| div().text_xl().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(t));
    let parts = article.blocks.iter().map(|block| match block {
        Block::Heading(t) => div().pt(px(6.)).text_lg().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(t.clone()),
        Block::Para(t) => div().text_color(p.text).line_height(gpui_kit::relative(1.6)).child(t.clone()),
        Block::Item(t) => div().flex().gap(px(8.)).text_color(p.text).child(div().text_color(p.ember).child("•")).child(div().flex_1().child(t.clone())),
        Block::Quote(t) => div().pl(px(14.)).border_l_2().border_color(gradient::with_alpha(p.ember, 0.5)).italic().text_color(p.muted).child(t.clone()),
        Block::Code(t) => div().p(px(12.)).rounded(px(10.)).bg(p.surface_sunken).font_family(mono.clone()).text_sm().text_color(p.text).child(t.clone()),
    });
    div().flex().flex_col().gap(px(12.)).children(title).children(parts).into_any_element()
}
