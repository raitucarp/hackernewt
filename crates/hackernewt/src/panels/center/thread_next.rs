//! Next story: at the end of a thread opened from a feed, a card for the
//! story after it in that feed. Opening it takes this thread's place, so
//! Back still returns to the feed.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, div, px};
use hn_api::{ItemId, StoryList};

use super::thread::ThreadView;
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
use crate::util::{format, time};

/// The story after `id` in `ids`.
pub fn after(ids: &[ItemId], id: ItemId) -> Option<ItemId> {
    let ix = ids.iter().position(|i| *i == id)?;
    ids.get(ix + 1).copied()
}

impl ThreadView {
    /// The feed this thread was opened from, and its story after this one.
    pub(super) fn next_story(&self, cx: &App) -> Option<(StoryList, ItemId)> {
        let Route::Feed(list) = AppState::nav(cx).read(cx).root().clone() else { return None };
        let ids = AppState::hub(cx).store().list(list)?.value;
        after(&ids, self.id).map(|next| (list, next))
    }

    pub(super) fn next_row(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = *Palette::get(cx);
        let Some((list, id)) = self.next_story(cx) else { return div().into_any_element() };
        let item = self.item(id, cx);
        let title = item.as_ref().map_or_else(|| format!("Story #{id}"), |i| i.title().to_string());
        let facts = item.map(|i| {
            let points = format!("{} {}", format::compact(i.score), format::noun(i.score.max(0) as usize, "point", "points"));
            let comments = format!("{} {}", format::compact(i.descendants), format::noun(i.descendants.max(0) as usize, "comment", "comments"));
            (i.author().to_string(), format!("· {points} · {comments} · {}", time::ago(i.time)))
        });
        let card = div()
            .id("thread-next")
            .flex()
            .items_center()
            .gap(px(14.))
            .mx(px(12.))
            .mb(px(16.))
            .px(px(18.))
            .py(px(14.))
            .rounded(px(16.))
            .border_1()
            .border_color(p.border)
            .bg(gradient::panel(&p, 160.))
            .cursor_pointer()
            .reach("Open the next story", &p)
            .hover(|el| el.bg(p.surface_hover))
            .on_click(move |_, _, cx| AppState::nav(cx).update(cx, |nav, cx| nav.replace(Route::Item(id), cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(div().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.ember).child(format!("Next in {}", list.label())))
                    .child(div().text_base().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(title))
                    .children(facts.map(|(by, rest)| {
                        div().flex().gap(px(4.)).text_xs().text_color(p.muted).child("by").child(crate::ui::user_name::UserName::new("next", by).color(p.muted)).child(rest)
                    })),
            )
            .child(glyph(AppIcon::ChevronRight, 18., p.muted));
        card.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_next_story_follows_this_one() {
        assert_eq!(super::after(&[5, 7, 9], 7), Some(9));
        assert_eq!(super::after(&[5, 7, 9], 9), None);
        assert_eq!(super::after(&[5, 7, 9], 4), None);
    }
}
