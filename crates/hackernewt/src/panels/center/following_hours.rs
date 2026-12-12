//! "By posting hour" on Following: the people you follow, ordered by when
//! they usually post (see `state::activity`), whoever is due soonest from
//! now first, each chip with that hour; people whose hour isn't known yet
//! come last, in their usual order. Turning it on asks for everyone's last
//! 30 days. The choice is remembered.

use gpui_kit::prelude::*;
use gpui_kit::{App, Div, SharedString, Stateful};

use crate::state::{activity, flags};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

pub fn on(cx: &App) -> bool {
    flags::get(flags::FOLLOW_BY_HOUR, false, cx)
}

/// `names`' places, with each one's usual hour: by hours from `now` to
/// it when on, otherwise as given.
pub fn rank(names: &[String], hour: impl Fn(&str) -> Option<u8>, now: u8, on: bool) -> Vec<(usize, Option<u8>)> {
    let mut out: Vec<(usize, Option<u8>)> = names.iter().enumerate().map(|(ix, name)| (ix, hour(name))).collect();
    if on {
        out.sort_by_key(|(ix, h)| (h.map_or(24, |h| (h + 24 - now) % 24), *ix));
    }
    out
}

/// The order for the chips now.
pub fn order(names: &[String], cx: &App) -> Vec<(usize, Option<u8>)> {
    let now = jiff::Timestamp::from_second(hn_cache::now()).map_or(0, |t| t.to_zoned_datetime(jiff::tz::TimeZone::system()).hour() as u8);
    let on = on(cx);
    rank(names, |name| on.then(|| activity::usual(name, cx)).flatten(), now, on)
}

/// A chip's words: the name, with its hour when ordered by it.
pub fn label(name: &str, hour: Option<u8>) -> SharedString {
    match hour {
        Some(h) => format!("{name} · {h:02}:00").into(),
        None => name.to_string().into(),
    }
}

/// The bar's switch.
pub fn button(names: &[String], p: &Palette, cx: &App) -> Stateful<Div> {
    let (on, names) = (on(cx), names.to_vec());
    pill("following-by-hour", if on { "By posting hour" } else { "Order by posting hour" }, AppIcon::Clock, on, p).on_click(move |_, _, cx| {
        if !on {
            names.iter().for_each(|name| activity::ensure(name, cx));
        }
        flags::set(flags::FOLLOW_BY_HOUR, !on, cx);
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn whoever_posts_soonest_comes_first() {
        let names = ["ana", "bo", "cy", "di"].map(String::from);
        let hours = |n: &str| match n {
            "ana" => Some(9),
            "bo" => Some(22),
            "di" => Some(15),
            _ => None,
        };
        let at = |on| super::rank(&names, hours, 14, on).into_iter().map(|(ix, _)| ix).collect::<Vec<_>>();
        assert_eq!(at(true), [3, 1, 0, 2]);
        assert_eq!(at(false), [0, 1, 2, 3]);
        assert_eq!(super::label("ana", Some(9)).as_ref(), "ana · 09:00");
    }
}
