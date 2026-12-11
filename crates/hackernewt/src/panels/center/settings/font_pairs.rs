//! Font pairings: an interface font, a reading font for posts and comments
//! and a code font that go together, chosen in one click. Each pairing
//! names fonts in order of preference and takes the first one installed;
//! one that finds none of its reading fonts isn't offered.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, div, px};

use super::super::{SettingsView, update_typography};
use crate::theme::Palette;
use crate::theme::typography::{self, SAME_FONT, SYSTEM_FONT, Typography};
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

pub struct Pair {
    pub name: &'static str,
    pub about: &'static str,
    pub ui: &'static [&'static str],
    pub reading: &'static [&'static str],
    pub mono: &'static [&'static str],
}

const CODE: &[&str] = &["Cascadia Mono", "JetBrains Mono", "SF Mono", "Menlo", "Consolas", "DejaVu Sans Mono"];

pub const PAIRS: [Pair; 4] = [
    Pair { name: "Clean", about: "The defaults: one sans-serif font everywhere", ui: &[SYSTEM_FONT], reading: &[SAME_FONT], mono: &[""] },
    Pair {
        name: "Bookish",
        about: "Posts and comments in a serif, like a printed page",
        ui: &[SYSTEM_FONT],
        reading: &["Charter", "Georgia", "Cambria", "DejaVu Serif"],
        mono: CODE,
    },
    Pair {
        name: "Editorial",
        about: "A magazine's serif for reading, a classic sans around it",
        ui: &["Helvetica Neue", "Segoe UI", "Inter", SYSTEM_FONT],
        reading: &["Iowan Old Style", "Palatino Linotype", "Palatino", "Book Antiqua", "Constantia"],
        mono: CODE,
    },
    Pair {
        name: "Terminal",
        about: "Everything you read in a monospace font",
        ui: &[SYSTEM_FONT],
        reading: &["Cascadia Code", "JetBrains Mono", "SF Mono", "Menlo", "Consolas"],
        mono: CODE,
    },
];

/// The first of `wanted` in `installed`; the app's own choices ("" is the
/// default monospace) always are.
fn first(wanted: &[&'static str], installed: &[SharedString]) -> Option<SharedString> {
    let have = |name: &&'static str| [SYSTEM_FONT, SAME_FONT, ""].contains(name) || installed.iter().any(|i| i.as_ref() == *name);
    wanted.iter().copied().find(have).map(SharedString::from)
}

/// `pair`'s fonts on this computer, if its interface and reading fonts are.
pub fn resolve(pair: &Pair, installed: &[SharedString]) -> Option<Typography> {
    Some(Typography { family: first(pair.ui, installed)?, reading: first(pair.reading, installed)?, mono: first(pair.mono, installed).unwrap_or_default(), size: 0. })
}

/// The pairings offered here, as buttons; the one in use is filled in.
pub fn pills(p: &Palette, cx: &mut Context<SettingsView>) -> AnyElement {
    let installed = typography::families("", cx);
    let now = Typography::get(cx).clone();
    let buttons = PAIRS.iter().filter_map(|pair| {
        let fonts = resolve(pair, &installed)?;
        let on = fonts.family == now.family && fonts.reading == now.reading && fonts.mono == now.mono;
        let reading = if fonts.reading == SAME_FONT { "the same font".into() } else { typography::label(&fonts.reading) };
        let tip: SharedString = format!("{}: {} for the interface, {reading} for posts", pair.about, typography::label(&fonts.family)).into();
        let id = SharedString::from(format!("font-pair-{}", pair.name.to_lowercase()));
        Some(pill(id, pair.name, AppIcon::Type, on, p).tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx)).on_click(cx.listener(move |this, _, window, cx| {
            let fonts = fonts.clone();
            update_typography(cx, |t| (t.family, t.reading, t.mono) = (fonts.family.clone(), fonts.reading.clone(), fonts.mono.clone()));
            this.ui_font.update(cx, |s, cx| s.set_selected_value(&fonts.family, window, cx));
            this.mono_font.update(cx, |s, cx| s.set_selected_value(&fonts.mono, window, cx));
            this.reading_font.update(cx, |s, cx| s.set_selected_value(&fonts.reading, window, cx));
        })))
    });
    div().flex().flex_wrap().gap(px(8.)).children(buttons).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_first_installed_font() {
        let installed: Vec<SharedString> = ["Georgia", "Consolas"].into_iter().map(SharedString::from).collect();
        let bookish = resolve(&PAIRS[1], &installed).expect("Georgia is there");
        assert_eq!((bookish.reading.as_ref(), bookish.mono.as_ref(), bookish.family.as_ref()), ("Georgia", "Consolas", SYSTEM_FONT));
        assert!(resolve(&PAIRS[2], &installed).is_none(), "no editorial serif installed");
        assert_eq!(resolve(&PAIRS[0], &[]).map(|t| t.mono), Some(SharedString::default()));
    }
}
