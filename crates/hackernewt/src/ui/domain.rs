//! A story's site, as a link to everything posted from it.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{Div, SharedString, Stateful, div};

use crate::state::{AppState, Route};
use crate::theme::Palette;
use crate::ui::reach::Reach as _;

/// `domain`, underlined on hover; clicking it lists more from the site.
pub fn link(id: impl Into<SharedString>, domain: String, p: &Palette) -> Stateful<Div> {
    let tip: SharedString = format!("More from {domain}").into();
    let go = domain.clone();
    div()
        .id(id.into())
        .min_w_0()
        .truncate()
        .text_color(p.muted)
        .cursor_pointer()
        .reach(tip.clone(), p)
        .hover(|el| el.underline().text_color(p.text))
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            AppState::go(Route::Domain(go.clone()), cx);
        })
        .child(domain)
}
