//! Root view: title bar over three resizable, floating panels, painted on a
//! gradient backdrop with soft "mesh" glows.

use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Render, Subscription, Window, div, px};

use crate::keys::{FocusReader, FocusSearch, OpenPalette, ShowShortcuts, TextBigger, TextReset, TextSmaller, ToggleFocus};
use crate::panels::center::CenterPanel;
use crate::panels::left::LeftPanel;
use crate::panels::palette::{CommandPalette, SearchFor};
use crate::panels::right::RightPanel;
use crate::panels::titlebar::AppTitleBar;
use crate::theme::{Palette, gradient};

/// How wide the center column grows in focus mode.
const FOCUS_WIDTH: f32 = 1180.;

pub struct Workspace {
    title_bar: Entity<AppTitleBar>,
    left: Entity<LeftPanel>,
    center: Entity<CenterPanel>,
    right: Entity<RightPanel>,
    palette: Entity<CommandPalette>,
    _stores: Vec<Subscription>,
}

impl Workspace {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Data changes never repaint the whole window: each view subscribes
        // to the batched changes it shows (see `state::batch`).
        let mut stores = vec![crate::window::remember_bounds(window, cx)];
        let title_bar = cx.new(|cx| AppTitleBar::new(window, cx));
        let palette = cx.new(|cx| CommandPalette::new(window, cx));
        // The palette's "Search Hacker News for …" goes to the title bar's box.
        stores.push(cx.subscribe_in(&palette, window, |this, _, SearchFor(text), window, cx| {
            this.title_bar.update(cx, |bar, cx| {
                bar.search_for(text, window, cx);
                bar.focus_search(window, cx);
            });
        }));
        // A search asked for from elsewhere, such as a profile.
        stores.push(cx.observe_global_in::<crate::panels::titlebar::SearchAsk>(window, |this, window, cx| {
            let Some(text) = cx.try_global::<crate::panels::titlebar::SearchAsk>().and_then(|ask| ask.0.clone()) else { return };
            this.title_bar.update(cx, |bar, cx| {
                bar.search_for(&text, window, cx);
                bar.focus_search(window, cx);
            });
        }));
        stores.push(cx.observe_global_in::<crate::panels::titlebar::SearchFocus>(window, |this, window, cx| {
            this.title_bar.update(cx, |bar, cx| bar.focus_search(window, cx));
        }));
        crate::demo::in_window(&title_bar, &palette, window, cx);
        let (left, center, right) = (cx.new(|cx| LeftPanel::new(window, cx)), cx.new(|cx| CenterPanel::new(window, cx)), cx.new(RightPanel::new));
        Self { title_bar, left, center, right, palette, _stores: stores }
    }
}

/// Change the text size from the keyboard and say what it is now.
fn text_size(by: Option<f32>, window: &mut Window, cx: &mut gpui_kit::App) {
    use gpui_kit::component::WindowExt as _;
    let size = crate::theme::typography::step(by, cx);
    window.push_notification(format!("Text size {size:.0} px"), cx);
}

/// Every keyboard shortcut in a dialog (`?` or F1); Esc closes it.
fn shortcut_sheet(window: &mut Window, cx: &mut gpui_kit::App) {
    use gpui_kit::component::WindowExt as _;
    window.open_dialog(cx, |dialog, _, cx| {
        let p = *Palette::get(cx);
        let title = div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child("Keyboard shortcuts");
        let note = div().pt(px(12.)).text_xs().text_color(p.subtle).child("Reading keys work when the center column has focus. Settings → Shortcuts has this list too.");
        dialog.title(title).w(px(1180.)).child(div().id("shortcut-sheet").child(crate::panels::center::settings::shortcuts::sheet(&p, cx)).child(note))
    });
}

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (p, focus) = (*Palette::get(cx), crate::state::focus_mode::on(cx));
        div()
            .on_action(cx.listener(|this, _: &FocusSearch, window, cx| {
                this.title_bar.update(cx, |bar, cx| bar.focus_search(window, cx));
            }))
            // Back to reading after Esc in the search box or a find bar.
            .on_action(cx.listener(|this, _: &FocusReader, window, cx| {
                this.center.update(cx, |center, cx| center.focus(window, cx));
            }))
            // The mouse's side buttons go back and forward, as in a browser.
            .on_mouse_down(gpui_kit::MouseButton::Navigate(gpui_kit::NavigationDirection::Back), |_, _, cx| {
                crate::state::AppState::nav(cx).update(cx, |nav, cx| nav.back(cx));
            })
            .on_mouse_down(gpui_kit::MouseButton::Navigate(gpui_kit::NavigationDirection::Forward), |_, _, cx| {
                crate::state::AppState::nav(cx).update(cx, |nav, cx| nav.forward(cx));
            })
            .on_action(|_: &ShowShortcuts, window, cx| shortcut_sheet(window, cx))
            .on_action(|_: &TextBigger, window, cx| text_size(Some(1.), window, cx))
            .on_action(|_: &TextSmaller, window, cx| text_size(Some(-1.), window, cx))
            .on_action(|_: &TextReset, window, cx| text_size(None, window, cx))
            .on_action(|_: &ToggleFocus, _, cx| crate::state::focus_mode::toggle(cx))
            .on_action(cx.listener(|this, _: &OpenPalette, window, cx| {
                this.palette.update(cx, |palette, cx| palette.toggle(window, cx));
            }))
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(gradient::page(&p))
            .text_color(p.text)
            .children(crate::ui::key_menu::overlay(cx))
            .child(
                // Tab walks the title bar, then the left, center and right panels.
                div().size_full().flex().flex_col().child(div().tab_group().tab_index(1).child(self.title_bar.clone())).child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .px(px(10.))
                        .pb(px(10.))
                        .when(focus, |el| {
                            el.child(
                                div().size_full().flex().justify_center().child(div().h_full().w_full().max_w(px(FOCUS_WIDTH)).tab_group().tab_index(3).child(self.center.clone())),
                            )
                        })
                        .when(!focus, |el| {
                            el.child(
                                h_resizable("main-split")
                                    .child(
                                        resizable_panel()
                                            .size(px(264.))
                                            .size_range(px(220.)..px(480.))
                                            .child(div().size_full().pr(px(5.)).tab_group().tab_index(2).child(self.left.clone())),
                                    )
                                    .child(
                                        resizable_panel().size_range(px(480.)..px(4000.)).child(div().size_full().px(px(5.)).tab_group().tab_index(3).child(self.center.clone())),
                                    )
                                    .child(
                                        resizable_panel()
                                            .size(px(296.))
                                            .size_range(px(240.)..px(560.))
                                            .child(div().size_full().pl(px(5.)).tab_group().tab_index(4).child(self.right.clone())),
                                    ),
                            )
                        }),
                ),
            )
            .child(self.palette.clone())
    }
}
