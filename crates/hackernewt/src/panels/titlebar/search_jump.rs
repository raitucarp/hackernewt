//! The search dropdown's single row when the text names a page outright
//! (`#123`, `@name` or a Hacker News link): open it, no search needed.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};

use super::search::SearchBox;
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};

/// What the row says for `route`, and its icon.
fn label(route: &Route) -> (String, AppIcon) {
    match route {
        Route::User(name) => (format!("Open {name}'s profile"), AppIcon::User),
        Route::Item(id) => (format!("Open item #{id}"), AppIcon::Thread),
        _ => ("Open this page".into(), AppIcon::Link),
    }
}

pub fn render(route: &Route, cx: &mut Context<SearchBox>) -> AnyElement {
    let p = *Palette::get(cx);
    let (title, icon) = label(route);
    let target = route.clone();
    div()
        .id("search-jump")
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(14.))
        .py(px(12.))
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.close(cx);
            AppState::go(target.clone(), cx);
        }))
        .child(div().size(px(32.)).flex_none().flex().items_center().justify_center().rounded(px(10.)).bg(gradient::accent_soft(&p, 135., 0.18)).child(glyph(icon, 15., p.ember)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(title))
                .child(div().text_xs().text_color(p.muted).child("Press Enter to open it")),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_name_what_they_open() {
        assert_eq!(label(&Route::Item(8863)).0, "Open item #8863");
        assert_eq!(label(&Route::User("pg".into())).0, "Open pg's profile");
    }
}
