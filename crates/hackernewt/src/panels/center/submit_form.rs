//! How the Submit page looks: the kind of story, title (with its length
//! and the prefix it will get), link, text, a few of Hacker News's rules
//! for that kind, and the button. Signed out, it offers to sign in.

use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, div, px};

use super::submit::SubmitView;
use crate::state::account;
use crate::state::settings_tab::{self, SettingsTab};
use crate::state::submit::{Kind, TITLE_MAX};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::util::browser;

const GUIDELINES: &str = "https://news.ycombinator.com/newsguidelines.html";
const SHOW_RULES: &str = "https://news.ycombinator.com/showhn.html";

/// A few of the rules for `kind`, in short.
fn rules(kind: Kind) -> &'static str {
    match kind {
        Kind::Link => "Use the original title, without editorializing, and leave out the site's name. The text, if any, becomes the first comment.",
        Kind::Ask => "A question for the community: no link. The text appears above the comments.",
        Kind::Show => "Something you made that people can try. Not for blog posts, sign-up pages or fundraisers. Add a link, a few words, or both.",
    }
}

fn link_hint(kind: Kind) -> &'static str {
    if kind == Kind::Link { "Required." } else { "Optional: where people can try it." }
}

fn field(label: &'static str, aside: Option<(String, bool)>, hint: Option<String>, control: AnyElement, p: &Palette) -> AnyElement {
    let head = div()
        .flex()
        .items_center()
        .child(div().flex_1().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(label))
        .when_some(aside, |el, (text, bad)| el.child(div().text_xs().text_color(if bad { p.rose } else { p.subtle }).child(text)));
    div().flex().flex_col().gap(px(6.)).child(head).child(control).when_some(hint, |el, hint| el.child(div().text_xs().text_color(p.subtle).child(hint))).into_any_element()
}

impl SubmitView {
    fn kinds(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let choices = Kind::ALL.map(|kind| {
            let on = kind == self.kind;
            let icon = match kind {
                Kind::Link => AppIcon::Link,
                Kind::Ask => AppIcon::NavAsk,
                Kind::Show => AppIcon::NavShow,
            };
            pill(SharedString::from(format!("submit-kind-{}", kind.label())), kind.label(), icon, on, p).on_click(cx.listener(move |this, _, _, cx| this.choose(kind, cx)))
        });
        div().flex().gap(px(8.)).children(choices).into_any_element()
    }

    pub(super) fn form(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = *Palette::get(cx);
        let page = div().id("submit-page").size_full().overflow_y_scrollbar();
        let Some(user) = account::user(cx) else {
            let card = div()
                .flex()
                .items_center()
                .gap(px(12.))
                .p(px(16.))
                .rounded(px(14.))
                .bg(p.surface_sunken)
                .border_1()
                .border_color(p.hairline)
                .child(glyph(AppIcon::Send, 16., p.ember))
                .child(div().flex_1().text_sm().text_color(p.muted).child("Sign in to Hacker News to submit stories."))
                .child(pill("submit-sign-in", "Sign in", AppIcon::Users, true, &p).on_click(|_, _, cx| settings_tab::open(SettingsTab::Account, cx)));
            return page.child(div().p(px(24.)).max_w(px(760.)).child(card)).into_any_element();
        };
        let (typed, full) = self.titles(cx);
        let length = full.chars().count();
        let sent_as = (full != typed.split_whitespace().collect::<Vec<_>>().join(" ")).then(|| format!("Sent as “{full}”"));
        let title = field("Title", Some((format!("{length} / {TITLE_MAX}"), length > TITLE_MAX)), sent_as, Input::new(&self.title).into_any_element(), &p);
        let link = self.kind.has_link().then(|| field("Link", None, Some(link_hint(self.kind).into()), Input::new(&self.url).into_any_element(), &p));
        let text = field("Text", None, None, Textarea::new(&self.text).into_any_element(), &p);
        let guides = div()
            .flex()
            .gap(px(8.))
            .child(pill("submit-guidelines", "Guidelines", AppIcon::External, false, &p).on_click(|_, _, cx| browser::open(GUIDELINES, cx)))
            .when(self.kind == Kind::Show, |el| {
                el.child(pill("submit-show-rules", "Show HN rules", AppIcon::External, false, &p).on_click(|_, _, cx| browser::open(SHOW_RULES, cx)))
            });
        let rules = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(14.))
            .rounded(px(12.))
            .bg(p.surface_sunken)
            .border_1()
            .border_color(p.hairline)
            .child(div().text_sm().text_color(p.muted).child(rules(self.kind)))
            .child(guides);
        let label = if self.sending { "Submitting…".to_string() } else { format!("Submit as @{user}") };
        let footer = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(div().flex_1().min_w_0().text_sm().text_color(p.rose).children(self.problem.clone()))
            .child(pill("submit-send", label, AppIcon::Send, true, &p).on_click(cx.listener(|this, _, window, cx| this.send(window, cx))));
        let body = div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .p(px(24.))
            .max_w(px(760.))
            .child(div().text_sm().text_color(p.muted).child("Post to Hacker News with your account. Everyone can see it as soon as it's sent."))
            .child(self.kinds(&p, cx))
            .child(title)
            .children(link)
            .child(text)
            .child(rules)
            .child(footer);
        page.child(body).into_any_element()
    }
}
