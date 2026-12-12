//! The top of the Domain page: the site's icon and name, how many stories
//! HN has from it, buttons to open the site or its HN page, and the
//! Newest / Popular switch, and Mute for a while (see `domain_mute`).
//! Also the buttons under the cards.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, Stateful, div, px};
use hn_api::algolia::SearchSort;
use hn_api::endpoints;

use super::domain::{DomainView, Status};
use crate::state::AppState;
use crate::theme::{Palette, gradient};
use crate::ui::icons::AppIcon;
use crate::ui::link_preview::site_icon;
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;
use crate::util::{browser, format};

fn sort_chip(label: &'static str, active: bool, p: &Palette) -> Stateful<Div> {
    div()
        .id(SharedString::from(format!("domain-sort-{label}")))
        .flex()
        .items_center()
        .px(px(14.))
        .h(px(30.))
        .rounded_full()
        .text_sm()
        .cursor_pointer()
        .reach(label, p)
        .border_1()
        .map(|el| {
            if active {
                el.bg(gradient::with_alpha(p.ember, 0.12)).border_color(p.ember).text_color(p.text)
            } else {
                el.border_color(p.border).text_color(p.muted).hover(|el| el.bg(p.surface_hover))
            }
        })
        .child(label)
}

pub fn header(view: &DomainView, p: &Palette, cx: &mut Context<DomainView>) -> AnyElement {
    let domain = view.domain.to_string();
    let home = format!("https://{domain}/");
    let previews = AppState::previews(cx);
    previews.update(cx, |store, cx| store.ensure(&home, cx));
    let icon = previews.read(cx).card(&home).and_then(|c| c.icon.clone());
    let count = match view.status {
        Status::Loading if view.total == 0 => "Looking for stories…".to_string(),
        _ => format!("{} {} on Hacker News", format::compact(view.total as i64), if view.total == 1 { "story" } else { "stories" }),
    };
    let (open_site, on_hn) = (home.clone(), endpoints::site_web(&domain));
    let badge =
        div().size(px(56.)).flex_none().flex().items_center().justify_center().rounded(px(16.)).bg(p.surface).border_1().border_color(p.border).child(site_icon(icon, 28., p));
    let actions = div()
        .flex()
        .gap(px(8.))
        .child(pill("domain-open", "Open site", AppIcon::External, false, p).on_click(move |_, _, cx| browser::open(&open_site, cx)))
        .child(pill("domain-hn", "View on HN", AppIcon::Globe, false, p).on_click(move |_, _, cx| browser::open(&on_hn, cx)))
        .child(super::domain_mute::button(&view.domain, p, cx));
    let title = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(div().truncate().text_xl().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child(domain))
        .child(div().text_sm().text_color(p.muted).child(count));
    let sorts = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(sort_chip("Newest", view.sort == SearchSort::Date, p).on_click(cx.listener(|this, _, _, cx| this.set_sort(SearchSort::Date, cx))))
        .child(sort_chip("Popular", view.sort == SearchSort::Relevance, p).on_click(cx.listener(|this, _, _, cx| this.set_sort(SearchSort::Relevance, cx))));
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .px(px(20.))
        .pt(px(18.))
        .pb(px(14.))
        .border_b_1()
        .border_color(p.hairline)
        .child(div().flex().items_center().gap(px(14.)).child(badge).child(title).child(actions))
        .child(sorts)
        .children(super::domain_stats::strip(&view.ids, (view.ids.len() as u64) < view.total, p, cx))
        .child(super::domain_yours::line(&view.domain, p, cx))
        .into_any_element()
}

/// "Show more": the next page of stories.
pub fn more(cx: &mut Context<DomainView>) -> AnyElement {
    let p = *crate::theme::Palette::get(cx);
    pill("domain-more", "Show more", AppIcon::Refresh, false, &p).on_click(cx.listener(|this, _, _, cx| this.load_more(cx))).into_any_element()
}

/// "Try again" after search failed.
pub fn retry(cx: &mut Context<DomainView>) -> AnyElement {
    let p = *crate::theme::Palette::get(cx);
    pill("domain-retry", "Try again", AppIcon::Refresh, true, &p).on_click(cx.listener(|this, _, _, cx| this.retry(cx))).into_any_element()
}
