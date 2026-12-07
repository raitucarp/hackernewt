//! The palette's rows (icon, title, hint, shortcut and kind) and the hint
//! line under them.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, div, px, uniform_list};

use super::CommandPalette;
use super::commands::Entry;
use crate::theme::{Palette, gradient};
use crate::ui::icons::glyph;

const ROW: f32 = 52.;
const ROWS_SHOWN: usize = 8;

fn keycap(text: &str, p: &Palette) -> impl IntoElement {
    div().px(px(6.)).h(px(20.)).flex().items_center().rounded(px(5.)).border_1().border_color(p.border).bg(p.surface_sunken).text_xs().text_color(p.muted).child(text.to_string())
}

fn row(ix: usize, entry: &Entry, selected: bool, p: &Palette, cx: &mut Context<CommandPalette>) -> AnyElement {
    let tint = if selected { p.ember } else { p.muted };
    div()
        .id(("palette-row", ix))
        .h(px(ROW))
        .w_full()
        .px(px(10.))
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded(px(12.))
        .cursor_pointer()
        .when(selected, |el| el.bg(gradient::with_alpha(p.ember, 0.12)))
        .on_mouse_move(cx.listener(move |this, _, _, cx| this.select(ix, cx)))
        .on_click(cx.listener(move |this, _, window, cx| this.run(ix, window, cx)))
        .child(div().size(px(32.)).flex_none().flex().items_center().justify_center().rounded(px(9.)).bg(gradient::with_alpha(tint, 0.14)).child(glyph(entry.icon, 15., tint)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).truncate().child(SharedString::from(entry.title.clone())))
                .child(div().text_xs().text_color(p.subtle).truncate().child(SharedString::from(entry.hint.clone()))),
        )
        .children(entry.keys.map(|keys| div().flex().gap(px(3.)).children(keys.split(' ').map(|k| keycap(k, p)))))
        .child(div().w(px(76.)).flex_none().flex().justify_end().child(div().text_xs().text_color(if selected { p.ember } else { p.subtle }).child(entry.kind.label())))
        .into_any_element()
}

pub(super) fn list(palette: &CommandPalette, cx: &mut Context<CommandPalette>) -> AnyElement {
    let p = *Palette::get(cx);
    if palette.results.is_empty() {
        return div().p(px(18.)).text_sm().text_color(p.muted).child("Nothing matches. Try fewer letters.").into_any_element();
    }
    let count = palette.results.len();
    let height = ROW * count.min(ROWS_SHOWN) as f32 + 12.;
    let items = uniform_list(
        "palette-rows",
        count,
        cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
            let p = *Palette::get(cx);
            let rows: Vec<(usize, Entry)> = range.filter_map(|ix| this.results.get(ix).cloned().map(|e| (ix, e))).collect();
            rows.into_iter().map(|(ix, entry)| row(ix, &entry, ix == this.selected, &p, cx)).collect::<Vec<_>>()
        }),
    )
    .track_scroll(&palette.scroll)
    .w_full()
    .px(px(6.))
    .py(px(6.))
    .h(px(height));
    items.into_any_element()
}

pub(super) fn footer(count: usize, p: &Palette) -> impl IntoElement {
    let hint = |keys: &'static [&'static str], what: &'static str| {
        div().flex().items_center().gap(px(4.)).children(keys.iter().map(|k| keycap(k, p))).child(div().text_xs().text_color(p.subtle).child(what))
    };
    div()
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(16.))
        .py(px(9.))
        .border_t_1()
        .border_color(p.hairline)
        .child(hint(&["↑", "↓"], "move"))
        .child(hint(&["Enter"], "open"))
        .child(hint(&["Esc"], "close"))
        .child(div().flex_1())
        .child(div().text_xs().text_color(p.subtle).child(format!("{count} {}", crate::util::format::noun(count, "result", "results"))))
}
