//! Before muting: as you type a word, site or person under Mute, a line
//! says how much it would have hidden from the past week, counting the
//! stories and comments loaded on this computer, so a word that catches
//! too much shows it before it's added.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div, px};
use hn_api::Item;

use crate::state::AppState;
use crate::state::filters::{Kind, Rules, clean};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::util::format;

const WEEK: i64 = 7 * 86_400;

/// Stories and comments posted since `since` that `rules` would hide.
pub fn count<'a>(rules: &Rules, items: impl Iterator<Item = &'a Item>, since: i64) -> (usize, usize) {
    items.filter(|item| item.time >= since).fold((0, 0), |(stories, comments), item| {
        if rules.find(item).is_some() {
            (stories + 1, comments)
        } else if rules.find_comment(item).is_some() {
            (stories, comments + 1)
        } else {
            (stories, comments)
        }
    })
}

/// "would hide 3 stories and 1 comment from the past week".
fn phrase(stories: usize, comments: usize) -> String {
    let mut parts = Vec::new();
    if stories > 0 {
        parts.push(format!("{stories} {}", format::noun(stories, "story", "stories")));
    }
    if comments > 0 {
        parts.push(format!("{comments} {}", format::noun(comments, "comment", "comments")));
    }
    match parts.is_empty() {
        true => "wouldn't hide anything loaded from the past week".to_string(),
        false => format!("would hide {} from the past week", parts.join(" and ")),
    }
}

/// The line for what's typed in `kind`'s box, if anything is.
pub fn line(kind: Kind, typed: &str, p: &Palette, cx: &App) -> Option<AnyElement> {
    let value = clean(kind, typed)?;
    let mut rules = Rules::default();
    rules.add(kind, value.clone());
    let (stories, comments) = count(&rules, AppState::items(cx).read(cx).all(), hn_cache::now() - WEEK);
    let shown = match kind {
        Kind::Word => format!("“{value}”"),
        Kind::Site => value,
        Kind::Person => format!("@{value}"),
    };
    let color = if stories + comments > 0 { p.ember } else { p.muted };
    Some(
        div()
            .id(gpui_kit::SharedString::from(format!("mute-preview-{kind:?}")))
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(12.))
            .py(px(8.))
            .rounded(px(10.))
            .bg(p.surface_sunken)
            .text_sm()
            .text_color(p.muted)
            .child(glyph(AppIcon::EyeOff, 14., color))
            .child(div().text_color(p.text).font_weight(gpui_kit::FontWeight::SEMIBOLD).child(shown))
            .child(phrase(stories, comments))
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_recent_stories_and_comments() {
        let mut rules = Rules::default();
        rules.add(Kind::Word, "rust".into());
        let story = |id, title: &str, time| Item { id, title: Some(title.into()), time, ..Item::default() };
        let comment = |id, text: &str, time| Item { id, text: Some(text.into()), time, ..Item::default() };
        let items = [story(1, "Rust 2.0", 100), story(2, "Go 2.0", 100), comment(3, "I like <i>Rust</i>", 100), comment(4, "Rust", 10), story(5, "Trusty", 100)];
        assert_eq!(count(&rules, items.iter(), 50), (1, 1));
        assert_eq!(phrase(1, 1), "would hide 1 story and 1 comment from the past week");
        assert_eq!(phrase(0, 3), "would hide 3 comments from the past week");
        assert_eq!(phrase(0, 0), "wouldn't hide anything loaded from the past week");
    }
}
