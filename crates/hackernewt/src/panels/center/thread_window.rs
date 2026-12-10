//! A thread in a window of its own (the window button over a thread, or
//! "Open in new window" in any post's menu): the thread as it shows in the center column,
//! under a slim title bar with the story's title. Reading keys work in it;
//! links and people open in the main window.

use gpui_kit::component::TitleBar;
use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, Context, Entity, FocusHandle, Focusable, MouseButton, Render, Window, WindowBounds, WindowControlArea, WindowOptions, div, open_window, px, size};
use hn_api::ItemId;

use super::super::thread::ThreadView;
use crate::keys::*;
use crate::panels::titlebar::controls::WindowControls;
use crate::state::AppState;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};

pub struct ThreadWindow {
    id: ItemId,
    thread: Entity<ThreadView>,
    focus: FocusHandle,
}

impl Focusable for ThreadWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// The story's title, once it has loaded.
fn title(id: ItemId, cx: &App) -> String {
    let store = AppState::items(cx).read(cx);
    store.story_of(id).and_then(|s| s.title.clone()).unwrap_or_else(|| "Thread".to_string())
}

/// Open `id`'s thread in a new window.
pub fn open(id: ItemId, cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(900.), px(860.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(560.), px(420.))),
        app_id: Some(crate::window::APP_ID.into()),
        ..TitleBar::window_options()
    };
    let opened = open_window(options, cx, |window, cx| {
        window.set_window_title(&format!("{} — HackerNewt", title(id, cx)));
        cx.new(|cx| {
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            ThreadWindow { id, thread: cx.new(|cx| ThreadView::new(id, window, cx)), focus }
        })
    });
    if let Err(err) = opened {
        log::warn!("could not open the thread window: {err}");
    }
}

fn drag(id: &'static str) -> impl IntoElement {
    let spacer = div().id(id).flex_1().min_w_0().h_full();
    if cfg!(target_os = "windows") {
        return spacer.window_control_area(WindowControlArea::Drag);
    }
    spacer.on_mouse_down(MouseButton::Left, |ev, window, _| if ev.click_count >= 2 { window.zoom_window() } else { window.start_window_move() })
}

impl Render for ThreadWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let name = title(self.id, cx);
        let bar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .h(px(44.))
            .pl(px(if cfg!(target_os = "macos") { 84. } else { 14. }))
            .child(glyph(AppIcon::Thread, 15., p.ember))
            .child(div().max_w(px(560.)).truncate().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(name))
            .child(drag("thread-window-drag"))
            .child(WindowControls::new(window.is_maximized()));
        let t = self.thread.clone();
        let on = move |f: fn(&mut ThreadView, &mut Window, &mut Context<ThreadView>)| {
            let t = t.clone();
            move |window: &mut Window, cx: &mut App| t.update(cx, |thread, cx| f(thread, window, cx))
        };
        let (next, prev, first, last, open, link) = (
            on(|t, _, cx| t.select(1, cx)),
            on(|t, _, cx| t.select(-1, cx)),
            on(|t, _, cx| t.select(-(1 << 20), cx)),
            on(|t, _, cx| t.select(1 << 20, cx)),
            on(|t, _, cx| t.open_selected(cx)),
            on(|t, _, cx| t.open_link(cx)),
        );
        let (reader, replies, find, new_next, new_prev) = (
            on(|t, _, cx| t.toggle_reader(cx)),
            on(|t, w, cx| t.toggle_collapse(w, cx)),
            on(|t, w, cx| t.open_find(w, cx)),
            on(|t, _, cx| t.step_new(1, cx)),
            on(|t, _, cx| t.step_new(-1, cx)),
        );
        div()
            .size_full()
            .flex()
            .flex_col()
            .track_focus(&self.focus)
            .key_context(reader_context(cx))
            .on_action(move |_: &SelectNext, w, cx| next(w, cx))
            .on_action(move |_: &SelectPrev, w, cx| prev(w, cx))
            .on_action(move |_: &SelectFirst, w, cx| first(w, cx))
            .on_action(move |_: &SelectLast, w, cx| last(w, cx))
            .on_action(move |_: &OpenSelected, w, cx| open(w, cx))
            .on_action(move |_: &OpenLink, w, cx| link(w, cx))
            .on_action(move |_: &ToggleReader, w, cx| reader(w, cx))
            .on_action(move |_: &ToggleReplies, w, cx| replies(w, cx))
            .on_action(move |_: &FindInThread, w, cx| find(w, cx))
            .on_action(move |_: &NextPage, w, cx| new_next(w, cx))
            .on_action(move |_: &PrevPage, w, cx| new_prev(w, cx))
            // Back belongs to the main window's pages, not this one.
            .on_action(|_: &GoBack, _, _| {})
            .bg(gradient::page(&p))
            .text_color(p.text)
            .child(bar)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .px(px(10.))
                    .pb(px(10.))
                    .child(div().size_full().rounded(px(18.)).overflow_hidden().bg(gradient::panel(&p, 200.)).child(self.thread.clone())),
            )
    }
}
