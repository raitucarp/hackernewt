//! Sign in to Hacker News to vote and reply. The password is sent once to
//! news.ycombinator.com and never stored; only the session cookie is kept.

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, Render, Subscription, Window, div, px};

use crate::state::account::{self, accounts};
use crate::theme::Palette;
use crate::ui::avatar::UserAvatar;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

pub struct AccountForm {
    acct: Entity<InputState>,
    pw: Entity<InputState>,
    _enter: Subscription,
}

impl AccountForm {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let acct = cx.new(|cx| InputState::new(window, cx).placeholder("Username"));
        let pw = cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("Password"));
        let enter = cx.subscribe_in(&pw, window, |this, _, event: &InputEvent, window, cx| {
            if let InputEvent::PressEnter { .. } = event {
                this.submit(window, cx);
            }
        });
        Self { acct, pw, _enter: enter }
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let acct = self.acct.read(cx).value().trim().to_string();
        let pw = self.pw.read(cx).value().to_string();
        if acct.is_empty() || pw.is_empty() || account::get(cx).busy {
            return;
        }
        // Clear the field right away so the password lives only in the request.
        self.pw.update(cx, |pw, cx| pw.set_value("", window, cx));
        account::sign_in(acct, pw, cx);
    }

    fn signed_in(user: String, p: &Palette) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(UserAvatar::new("account", user.clone()).size(36.))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(format!("@{user}")))
                    .child(div().text_xs().text_color(p.muted).child("Upvote from any card; reply under a thread's main post.")),
            )
            .child(pill("account-add", "Add account", AppIcon::UserPlus, false, p).on_click(|_, _, cx| accounts::set_adding(true, cx)))
            .child(pill("account-sign-out", "Sign out", AppIcon::Back, false, p).on_click(|_, _, cx| account::sign_out(cx)))
            .into_any_element()
    }

    /// The other accounts kept on this device, to switch to or forget.
    fn others(names: Vec<String>, p: &Palette) -> impl IntoElement {
        div().flex().flex_col().gap(px(8.)).pt(px(10.)).border_t_1().border_color(p.hairline).children(names.into_iter().enumerate().map(|(i, name)| {
            let (switch, forget) = (name.clone(), name.clone());
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(UserAvatar::new(format!("account-other-{i}"), name.clone()).size(28.))
                .child(div().flex_1().text_sm().text_color(p.text).child(format!("@{name}")))
                .child(pill(format!("account-switch-{i}"), "Switch", AppIcon::Swap, false, p).on_click(move |_, _, cx| accounts::switch(&switch, cx)))
                .child(pill(format!("account-forget-{i}"), "Forget", AppIcon::Close, false, p).on_click(move |_, _, cx| accounts::forget(&forget, cx)))
        }))
    }
}

impl Render for AccountForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let state = account::get(cx);
        let (busy, status) = (state.busy, state.status.clone());
        let (others, adding) = (accounts::others(cx), accounts::adding(cx));
        let body = match account::user(cx).filter(|_| !adding) {
            Some(user) => Self::signed_in(user, &p),
            None => div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(div().w(px(220.)).child(Input::new(&self.acct)))
                .child(div().w(px(220.)).child(Input::new(&self.pw)))
                .child(
                    pill("account-sign-in", if busy { "Signing in…" } else { "Sign in" }, AppIcon::Users, true, &p)
                        .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx))),
                )
                .when(adding, |el| el.child(pill("account-add-cancel", "Cancel", AppIcon::Close, false, &p).on_click(|_, _, cx| accounts::set_adding(false, cx))))
                .into_any_element(),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(14.))
            .rounded(px(14.))
            .bg(p.surface_sunken)
            .border_1()
            .border_color(p.hairline)
            .child(body)
            .when(!others.is_empty(), |el| el.child(Self::others(others, &p)))
            .when_some(status, |el, status| el.child(div().text_xs().text_color(p.muted).child(status)))
            .child(div().text_xs().text_color(p.subtle).child(
                "Your password goes straight to news.ycombinator.com and is never saved. HackerNewt keeps only the session cookie, in its local cache; Sign out forgets it on this device.",
            ))
    }
}
