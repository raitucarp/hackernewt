//! Root view: title bar over three resizable, floating panels, painted on a
//! gradient backdrop with soft "mesh" glows.

use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Render, Subscription, Window, div, px};

use crate::keys::FocusSearch;
use crate::panels::center::CenterPanel;
use crate::panels::left::LeftPanel;
use crate::panels::right::RightPanel;
use crate::panels::titlebar::AppTitleBar;
use crate::theme::{Palette, gradient};

pub struct Workspace {
    title_bar: Entity<AppTitleBar>,
    left: Entity<LeftPanel>,
    center: Entity<CenterPanel>,
    right: Entity<RightPanel>,
    _stores: Vec<Subscription>,
}

impl Workspace {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Data changes never repaint the whole window: each view subscribes
        // to the batched changes it shows (see `state::batch`).
        let stores = vec![crate::window::remember_bounds(window, cx)];
        let title_bar = cx.new(|cx| AppTitleBar::new(window, cx));
        crate::demo::in_window(&title_bar, window, cx);
        Self { title_bar, left: cx.new(|cx| LeftPanel::new(window, cx)), center: cx.new(|cx| CenterPanel::new(window, cx)), right: cx.new(RightPanel::new), _stores: stores }
    }
}

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        div()
            .on_action(cx.listener(|this, _: &FocusSearch, window, cx| {
                this.title_bar.update(cx, |bar, cx| bar.focus_search(window, cx));
            }))
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(gradient::page(&p))
            .text_color(p.text)
            .child(
                div().size_full().flex().flex_col().child(self.title_bar.clone()).child(
                    div().flex_1().min_h_0().px(px(10.)).pb(px(10.)).child(
                        h_resizable("main-split")
                            .child(resizable_panel().size(px(264.)).size_range(px(220.)..px(480.)).child(div().size_full().pr(px(5.)).child(self.left.clone())))
                            .child(resizable_panel().size_range(px(480.)..px(4000.)).child(div().size_full().px(px(5.)).child(self.center.clone())))
                            .child(resizable_panel().size(px(296.)).size_range(px(240.)..px(560.)).child(div().size_full().pl(px(5.)).child(self.right.clone()))),
                    ),
                ),
            )
    }
}
