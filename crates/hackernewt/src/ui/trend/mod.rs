//! Score trends: how a story's points and comments grew since it was
//! posted. A small line sits beside the points of every story; a thread
//! shows both lines large (see [`panel`]).

mod model;
mod panel;
mod spark;

pub use model::Trend;
pub use panel::panel;
pub use spark::Spark;

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};
use hn_api::Item;

use crate::state::{AppState, prefs};
use crate::theme::Palette;

const HOUR: i64 = 3600;

/// The story's trend, when trends are on and there is a line to draw.
pub fn of(item: &Item, cx: &App) -> Option<Trend> {
    if !prefs::get(cx).trends || !hn_cache::history::tracked(item) {
        return None;
    }
    let samples = AppState::items(cx).read(cx).trend(item.id)?;
    Trend::of(item, &samples).filter(Trend::drawable)
}

/// The small points line with the last hour's gain, for a story's action row.
pub fn mini(item: &Item, key: &SharedString, cx: &App) -> Option<AnyElement> {
    let trend = of(item, cx)?;
    let p = *Palette::get(cx);
    let now = hn_cache::now();
    let gain = trend.points.gain(HOUR, now);
    let tip: SharedString = format!("Points since it was posted: {} in the last hour", model::signed(gain)).into();
    let spark = Spark::new(trend.points.clone(), (trend.start, trend.end), trend.first_seen, p.ember).size(Some(58.), 18.);
    Some(
        div()
            .id(SharedString::from(format!("{key}-trend")))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .px(px(8.))
            .py(px(4.))
            .rounded_full()
            .hover(|el| el.bg(p.surface_hover))
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .child(spark)
            .when(gain > 0, |el| {
                el.child(div().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.ember).child(format!("+{}", crate::util::format::compact(gain))))
            })
            .into_any_element(),
    )
}
