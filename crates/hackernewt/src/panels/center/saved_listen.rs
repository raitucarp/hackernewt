//! The Listen strip on Read later (see `state::listen`): "Listen to Read
//! later" while quiet; while reading, which story of how many with its
//! title, Next and Stop. Under it, the queue's tools (see `later_tools`).

#[path = "later_tools.rs"]
pub(super) mod tools;

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div, px};

use crate::state::{AppState, listen};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

pub(super) fn strip(count: usize, p: &Palette, cx: &App) -> Option<AnyElement> {
    if count == 0 {
        return None;
    }
    let base = div().flex().flex_none().items_center().gap(px(8.)).px(px(14.)).py(px(8.)).border_b_1().border_color(p.hairline).text_sm();
    let Some((id, at, of)) = listen::now(cx) else {
        let note = format!("Hear the {count} {} one after another: each title, then its article", crate::util::format::noun(count, "story", "stories"));
        return Some(
            base.text_color(p.muted)
                .child(glyph(AppIcon::Volume, 14., p.muted))
                .child(div().flex_1().min_w_0().truncate().child(note))
                .child(pill("later-listen", "Listen to Read later", AppIcon::Play, false, p).on_click(|_, _, cx| listen::start(cx)))
                .into_any_element(),
        );
    };
    let title = AppState::items(cx).read(cx).get(id).map(|i| i.title().to_string()).unwrap_or_else(|| "Getting the story…".into());
    Some(
        base.bg(gradient::with_alpha(p.ember, 0.08))
            .text_color(p.text)
            .child(glyph(AppIcon::Volume, 14., p.ember))
            .child(div().flex_none().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.ember).child(format!("{at} OF {of}")))
            .child(div().flex_1().min_w_0().truncate().child(title))
            .child(pill("later-listen-next", "Next", AppIcon::ChevronRight, false, p).on_click(|_, _, cx| listen::next(cx)))
            .child(pill("later-listen-stop", "Stop", AppIcon::Close, true, p).on_click(|_, _, cx| listen::stop(cx)))
            .into_any_element(),
    )
}
