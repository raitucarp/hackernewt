//! The Inbox page: direct replies to the watched user's newest posts,
//! newest first, each under a line saying what it answers. Opening it marks
//! every reply seen; the ones that were unread keep a "New" tag meanwhile.

use std::collections::HashSet;

use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Render, SharedString, Subscription, Window, div, px};
use hn_api::{Item, ItemId};
use hn_sync::INBOX_WATCHED;

use crate::state::batch::{Changed, on_media};
use crate::state::inbox::{self, Inbox, Status};
use crate::state::settings_tab::{self, SettingsTab};
use crate::state::{AppState, Route, account};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::name_prompt;
use crate::ui::pill::pill;
use crate::ui::post::{Density, PostCard};
use crate::ui::skeleton::PostSkeleton;
use crate::util::html;

pub struct InboxView {
    /// Replies and the posts they answer; other item changes are ignored.
    shown: HashSet<ItemId>,
    _subs: Vec<Subscription>,
}

impl InboxView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        inbox::open(cx);
        let mut subs = Vec::from(on_media(cx));
        subs.push(cx.observe_global::<Inbox>(|this, cx| {
            // Replies that arrive while the page is open are seen at once.
            inbox::mark_seen(cx);
            this.track(cx);
        }));
        subs.push(cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
            if changed.touches(&this.shown) {
                cx.notify();
            }
        }));
        let mut this = Self { shown: HashSet::new(), _subs: subs };
        this.track(cx);
        this
    }

    fn track(&mut self, cx: &mut Context<Self>) {
        let ids = inbox::replies(cx);
        let store = AppState::items(cx).read(cx);
        let parents: Vec<ItemId> = ids.iter().filter_map(|id| store.get(*id)?.parent).collect();
        self.shown = ids.into_iter().chain(parents).collect();
        cx.notify();
    }
}

fn ask_name(window: &mut Window, cx: &mut App) {
    let current = inbox::name(cx).unwrap_or_default();
    name_prompt::ask("Watch replies to", &current, "Hacker News username", "Watch", |name, _, cx| inbox::set_name(&name, cx), window, cx);
}

/// What a reply answers, with a "New" tag if it was unread.
fn answers(reply: &Item, parent: Option<&Item>, new: bool, p: &Palette) -> impl IntoElement {
    let (what, quote) = match parent {
        Some(post) if post.is_comment() => ("On your comment", html::excerpt(post.text.as_deref().unwrap_or_default(), 100)),
        Some(post) => ("On your story", post.title().to_string()),
        None => ("On your post", String::new()),
    };
    div()
        .id(SharedString::from(format!("inbox-on-{}", reply.id)))
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(6.))
        .text_xs()
        .text_color(p.muted)
        .when_some(reply.parent, |el, id| el.cursor_pointer().hover(|el| el.text_color(p.text)).on_click(move |_, _, cx| AppState::go(Route::Item(id), cx)))
        .child(glyph(AppIcon::Comment, 12., p.muted))
        .child(div().flex_none().child(what))
        .when(!quote.is_empty(), |el| el.child(div().min_w_0().truncate().child(format!("“{quote}”"))))
        .when(new, |el| {
            el.child(
                div()
                    .flex_none()
                    .ml_auto()
                    .px(px(7.))
                    .rounded_full()
                    .bg(gradient::with_alpha(p.ember, 0.15))
                    .text_color(p.ember)
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .child("New"),
            )
        })
}

fn bar(name: &str, p: &Palette, cx: &App) -> impl IntoElement {
    let status = match cx.global::<Inbox>().status {
        Status::Checking => " · Checking…",
        Status::Failed => " · Could not reach Hacker News",
        Status::Idle => "",
    };
    // A chosen name can be dropped: back to the account, or no inbox at all.
    let reset = inbox::chosen(cx).then(|| if account::user(cx).is_some() { "Use my account" } else { "Stop watching" });
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .px(px(16.))
        .py(px(10.))
        .border_b_1()
        .border_color(p.hairline)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .gap(px(4.))
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child("Replies to")
                        .child(crate::ui::user_name::UserName::new("inbox", name.to_string()).label(format!("@{name}"))),
                )
                .child(div().text_xs().text_color(p.muted).truncate().child(format!("Direct replies to the last {INBOX_WATCHED} posts, checked every few minutes{status}"))),
        )
        .when_some(reset, |el, label| el.child(pill("inbox-reset", label, AppIcon::User, false, p).on_click(|_, _, cx| inbox::set_name("", cx))))
        .child(pill("inbox-name", "Watch another name", AppIcon::User, false, p).on_click(|_, window, cx| ask_name(window, cx)))
        .child(pill("inbox-check", "Check now", AppIcon::Refresh, false, p).on_click(|_, _, cx| inbox::check(cx)))
}

/// No account and no name yet: what the inbox does and how to start it.
fn welcome(p: &Palette) -> AnyElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.))
        .px(px(32.))
        .child(glyph(AppIcon::Inbox, 36., p.ember))
        .child(div().text_lg().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child("Know when someone replies"))
        .child(div().max_w(px(460.)).text_sm().text_color(p.muted).text_center().child(
            "Hacker News doesn't tell you when someone answers you. HackerNewt can: it watches your newest posts and counts new replies here. \
             Replies are public, so a username is enough; signing in works too.",
        ))
        .child(
            div()
                .flex()
                .gap(px(8.))
                .child(pill("inbox-watch", "Watch a username", AppIcon::Inbox, true, p).on_click(|_, window, cx| ask_name(window, cx)))
                .child(pill("inbox-sign-in", "Sign in", AppIcon::User, false, p).on_click(|_, _, cx| settings_tab::open(SettingsTab::Account, cx))),
        )
        .into_any_element()
}

fn note(text: String, p: &Palette) -> AnyElement {
    div().p(px(20.)).text_sm().text_color(p.muted).child(text).into_any_element()
}

impl Render for InboxView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let Some(name) = inbox::name(cx) else { return welcome(&p) };
        let (status, new_after) = (cx.global::<Inbox>().status, cx.global::<Inbox>().new_after);
        let store = AppState::items(cx).read(cx);
        let entries: Vec<AnyElement> = inbox::replies(cx)
            .into_iter()
            .filter_map(|id| store.get(id))
            .map(|reply| {
                let parent = reply.parent.and_then(|id| store.get(id));
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(answers(reply, parent, reply.time > new_after, &p))
                    .child(PostCard::new("inbox", reply.clone()).density(Density::Compact).full_text().framed())
                    .into_any_element()
            })
            .collect();
        let body = match (inbox::checked(cx), status) {
            (false, Status::Failed) => vec![note("Could not reach Hacker News. Check now to try again.".into(), &p)],
            (false, _) => (0..4).map(|_| PostSkeleton::new(2).into_any_element()).collect(),
            (true, _) if entries.is_empty() => vec![note(format!("No replies to @{name}'s last {INBOX_WATCHED} posts yet. New ones show up here within a few minutes."), &p)],
            (true, _) => entries,
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(bar(&name, &p, cx))
            .child(div().id("inbox-scroll").flex_1().min_h_0().overflow_y_scrollbar().child(div().p(px(12.)).flex().flex_col().gap(px(16.)).children(body)))
            .into_any_element()
    }
}
