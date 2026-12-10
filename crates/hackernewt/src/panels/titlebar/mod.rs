//! Custom title bar: brand, search, the offline badge, the update notice,
//! the command palette, settings, theme toggle and window controls.
//! Empty spacers drag the window; buttons act on press.

mod controls;
mod offline;
mod search;
mod search_failed;
mod search_group;
mod search_header;
mod search_jump;
mod search_keys;
mod search_local;
mod search_more;
mod search_pin;
mod search_recent;
mod search_results;
mod search_since;
mod search_words;
mod update;

use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, MouseButton, Render, Window, WindowControlArea, div, img, px};

use crate::assets::LOGO;
use crate::state::AppState;
use crate::theme::{self, Palette};
use crate::ui::icons::{AppIcon, glyph};
use search::SearchBox;

pub use search_words::parse as parse_words;

pub const HEIGHT: f32 = 52.;

/// A search asked for from elsewhere (a profile's "Search their posts"),
/// put in the box by the workspace.
#[derive(Default)]
pub struct SearchAsk(pub Option<String>);

impl gpui_kit::Global for SearchAsk {}

/// Search for `text` in the title bar's box, with the caret after it.
pub fn ask(text: String, cx: &mut gpui_kit::App) {
    cx.set_global(SearchAsk(Some(text)));
}

pub struct AppTitleBar {
    search: Entity<SearchBox>,
    should_move: bool,
}

impl AppTitleBar {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Repaint when going offline or back online.
        cx.observe(&AppState::live(cx), |_, _, cx| cx.notify()).detach();
        Self { search: cx.new(|cx| SearchBox::new(window, cx)), should_move: false }
    }

    pub fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| search.focus(window, cx));
    }

    /// Search for `text` as if it were typed (demo mode).
    pub fn search_for(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| search.show(text, window, cx));
    }
}

/// Inside the drag region a press arrives as a non-client click and Windows
/// swallows the release in its move loop, so title-bar buttons act on press
/// and claim it (which also keeps the window from moving).
fn on_press(action: impl Fn(&mut gpui_kit::App) + 'static) -> impl Fn(&gpui_kit::MouseDownEvent, &mut Window, &mut gpui_kit::App) + 'static {
    move |_, window, cx| {
        window.prevent_default();
        cx.stop_propagation();
        action(cx);
    }
}

fn brand(p: &Palette) -> impl IntoElement {
    div()
        .id("brand")
        .occlude()
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, on_press(|cx| AppState::go(crate::state::Route::Feed(hn_api::StoryList::Top), cx)))
        .child(img(LOGO).size(px(28.)).flex_none())
        .child(div().text_size(gpui_kit::rems(1.2)).font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child("HackerNewt"))
}

fn palette_button(p: &Palette) -> impl IntoElement {
    let tip = if cfg!(target_os = "macos") { "Command palette (⌘P)" } else { "Command palette (Ctrl+P)" };
    div()
        .id("palette-button")
        .occlude()
        .size(px(34.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover))
        .tooltip(move |window, cx| gpui_kit::component::tooltip::Tooltip::new(tip).build(window, cx))
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
            window.dispatch_action(Box::new(crate::keys::OpenPalette), cx);
        })
        .child(glyph(AppIcon::Command, 17., p.muted))
}

fn settings_button(p: &Palette) -> impl IntoElement {
    div()
        .id("settings-button")
        .occlude()
        .size(px(34.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover))
        .on_mouse_down(MouseButton::Left, on_press(|cx| AppState::go(crate::state::Route::Settings, cx)))
        .child(glyph(AppIcon::Settings, 17., p.muted))
}

fn theme_toggle(p: &Palette) -> impl IntoElement {
    let icon = if p.dark { AppIcon::Sun } else { AppIcon::Moon };
    div()
        .id("theme-toggle")
        .occlude()
        .size(px(34.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover))
        .on_mouse_down(MouseButton::Left, on_press(theme::toggle))
        .child(glyph(icon, 17., p.muted))
}

impl AppTitleBar {
    /// Empty stretch of the bar that moves the window. Only these spacers are
    /// drag regions, so no button ever sits inside a caption hit-test area.
    fn drag_spacer(&self, id: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        let spacer = div().id(id).flex_1().h_full();
        if cfg!(target_os = "windows") {
            return spacer.window_control_area(WindowControlArea::Drag);
        }
        spacer
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &gpui_kit::MouseDownEvent, window, _| {
                    if ev.click_count >= 2 {
                        window.zoom_window();
                    } else {
                        this.should_move = true;
                    }
                }),
            )
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| this.should_move = false))
            .on_mouse_move(cx.listener(|this, ev: &gpui_kit::MouseMoveEvent, window, _| {
                if this.should_move && ev.pressed_button == Some(MouseButton::Left) {
                    this.should_move = false;
                    window.start_window_move();
                }
            }))
    }
}

impl Render for AppTitleBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let section = || div().flex_1().flex().items_center().h_full();
        div()
            .id("title-bar")
            .flex()
            .flex_none()
            .items_center()
            .h(px(HEIGHT))
            .pl(px(if cfg!(target_os = "macos") { 84. } else { 16. }))
            .child(section().child(brand(&p)).child(self.drag_spacer("drag-start", cx)))
            .child(div().w(px(560.)).flex_shrink(1.).occlude().child(self.search.clone()))
            .child(
                section()
                    .gap(px(6.))
                    .child(self.drag_spacer("drag-end", cx))
                    .children(offline::badge(&p, cx))
                    .children(update::button(&p, cx))
                    .child(palette_button(&p))
                    .child(settings_button(&p))
                    .child(theme_toggle(&p))
                    .child(controls::WindowControls::new(window.is_maximized())),
            )
    }
}
