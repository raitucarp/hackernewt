//! The reply box under a thread's focused post. Signed out, it offers to
//! sign in instead. Posting goes through the account's session cookie.
//! What's typed is kept as a draft (see `state::drafts`), and Ctrl+Enter
//! (⌘↩ on macOS) sends it. Text that uses Hacker News's formatting gets a
//! preview of how it will look (see `util::hn_format`).

use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Focusable as _, Global, Render, SharedString, Subscription, Window, div, px};
use hn_api::ItemId;

use crate::state::{account, drafts};
use crate::theme::Palette;
use crate::ui::avatar::UserAvatar;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

/// Shift+R asked to reply to this post: its box takes the cursor once drawn.
#[derive(Default)]
struct Wanted(Option<ItemId>);

impl Global for Wanted {}

pub(super) fn want(id: ItemId, cx: &mut App) {
    cx.set_global(Wanted(Some(id)));
}

pub(super) fn wanted(cx: &App) -> Option<ItemId> {
    cx.try_global::<Wanted>().and_then(|w| w.0)
}

pub struct Composer {
    parent: ItemId,
    input: Entity<TextareaState>,
    sending: bool,
    /// The last outcome: (message, is_error).
    notice: Option<(SharedString, bool)>,
    _typing: Subscription,
}

impl Composer {
    pub fn new(parent: ItemId, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let draft = drafts::get(parent, cx);
        let input = cx.new(|cx| {
            let state = TextareaState::new(window, cx).auto_grow(3, 12).placeholder("Post your reply");
            match draft {
                Some(text) => state.default_value(text),
                None => state,
            }
        });
        let typing = cx.subscribe_in(&input, window, |this, input, event: &InputEvent, window, cx| match event {
            InputEvent::Change => {
                drafts::put(this.parent, &input.read(cx).value(), cx);
                cx.notify();
            }
            InputEvent::PressEnter { secondary: true, .. } => this.send(window, cx),
            _ => {}
        });
        Self { parent, input, sending: false, notice: None, _typing: typing }
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.input.read(cx).value().trim().to_string();
        if text.is_empty() || self.sending {
            return;
        }
        self.sending = true;
        self.notice = None;
        cx.notify();
        let task = account::reply(self.parent, text, cx);
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.sending = false;
                this.notice = Some(match result {
                    Ok(()) => {
                        this.input.update(cx, |input, cx| input.set_value("", window, cx));
                        drafts::put(this.parent, "", cx);
                        ("Reply posted. It shows up here within a few seconds.".into(), false)
                    }
                    Err(err) => (err.into(), true),
                });
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for Composer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        if wanted(cx) == Some(self.parent) {
            cx.set_global(Wanted(None));
            if account::user(cx).is_some() {
                self.input.read(cx).focus_handle(cx).focus(window, cx);
            }
        }
        let shell = div().flex().gap(px(12.)).mx(px(12.)).mb(px(8.)).p(px(12.)).rounded(px(14.)).bg(p.surface_sunken).border_1().border_color(p.hairline);
        let Some(user) = account::user(cx) else {
            return shell
                .items_center()
                .child(glyph(AppIcon::Comment, 16., p.ember))
                .child(div().flex_1().text_sm().text_color(p.muted).child("Sign in to Hacker News to reply and vote."))
                .child(
                    pill("composer-sign-in", "Sign in", AppIcon::Users, true, &p)
                        .on_click(|_, _, cx| crate::state::settings_tab::open(crate::state::settings_tab::SettingsTab::Account, cx)),
                );
        };
        let label = if self.sending { "Posting…" } else { "Reply" };
        let send = if cfg!(target_os = "macos") { "⌘↩ sends" } else { "Ctrl+Enter sends" };
        let send = format!("*italics* · two spaces before a line for code · {send}");
        let text = self.input.read(cx).value().to_string();
        let preview = crate::util::hn_format::formatted(&text).then(|| {
            let html = crate::util::hn_format::to_html(&text);
            div()
                .id("composer-preview")
                .flex()
                .flex_col()
                .gap(px(4.))
                .px(px(12.))
                .py(px(10.))
                .rounded(px(10.))
                .border_1()
                .border_color(p.hairline)
                .child(div().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.subtle).child("Preview: how it will look"))
                .child(crate::ui::rich_text::RichText::new("composer-preview-text", &html))
        });
        shell.child(UserAvatar::new("composer", user).size(32.)).child(
            div().flex_1().min_w_0().flex().flex_col().gap(px(8.)).child(Textarea::new(&self.input)).children(preview).child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().flex_1().min_w_0().text_xs().map(|el| match self.notice.clone() {
                        Some((text, error)) => el.text_color(if error { p.rose } else { p.live }).child(text),
                        None => el.text_color(p.subtle).child(send),
                    }))
                    .child(pill("composer-send", label, AppIcon::Send, true, &p).on_click(cx.listener(|this, _, window, cx| this.send(window, cx)))),
            ),
        )
    }
}
