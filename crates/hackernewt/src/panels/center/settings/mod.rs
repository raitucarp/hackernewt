//! Settings, with vertical tabs: Appearance (themes, typography), Account,
//! Avatars, Data & sync, Browser, Shortcuts and About.

mod about;
mod account;
mod avatar_params;
mod avatar_parts;
mod avatar_parts_view;
mod avatar_tiles;
mod avatars;
mod browser;
mod controls;
mod data;
mod data_rows;
mod desktop;
mod digest;
mod filter_rows;
mod filters;
mod following;
mod fonts;
mod inbox;
mod keys_tab;
mod left_panel;
mod morning;
mod quiet;
mod reading;
mod rising;
pub(crate) mod shortcuts;
mod sync_folder;
mod tabs;
mod theme_auto;
mod watching;

pub(crate) use tabs::meta as tab_meta;
mod themes;
mod updates;

use gpui_kit::component::IndexPath;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::select::{SearchableVec, SelectEvent, SelectItem, SelectState};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, Render, SharedString, Subscription, Window, div, px};

use crate::state::settings_tab::{self, SettingsTab};
use crate::theme::typography::{self, SYSTEM_FONT, Typography};
use crate::theme::{self, Palette};
use crate::ui::icons::glyph;

/// One font in a picker; each row previews itself in its own face.
#[derive(Clone)]
pub struct FontItem {
    family: SharedString,
    label: SharedString,
}

impl SelectItem for FontItem {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &SharedString {
        &self.family
    }

    fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let face = if self.family.is_empty() || self.family == SYSTEM_FONT { None } else { Some(self.family.clone()) };
        div().when_some(face, |el, face| el.font_family(face)).child(self.label.clone())
    }
}

type FontState = Entity<SelectState<SearchableVec<FontItem>>>;

pub struct SettingsView {
    ui_font: FontState,
    mono_font: FontState,
    reading_font: FontState,
    account: Entity<account::AccountForm>,
    avatars: Entity<avatars::AvatarForm>,
    data: Entity<data::DataPane>,
    browser: Entity<browser::BrowserForm>,
    filters: Entity<filters::FiltersPane>,
    /// Result of the last folder action, shown under the theme gallery.
    pub(super) notice: Option<SharedString>,
    _subscriptions: Vec<Subscription>,
}

fn font_state(first: &str, current: &str, window: &mut Window, cx: &mut Context<SettingsView>) -> FontState {
    let items: Vec<FontItem> = typography::families(first, cx).into_iter().map(|family| FontItem { label: typography::label(&family), family }).collect();
    let row = items.iter().position(|item| item.family == current).unwrap_or(0);
    cx.new(|cx| SelectState::new(SearchableVec::new(items), Some(IndexPath::default().row(row)), window, cx).searchable(true))
}

impl SettingsView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let current = Typography::get(cx).clone();
        let ui_font = font_state(SYSTEM_FONT, &current.family, window, cx);
        let mono_font = font_state("", &current.mono, window, cx);
        let reading_font = font_state(typography::SAME_FONT, &current.reading, window, cx);
        let subscriptions = vec![
            on_font(&ui_font, |t, family| t.family = family, window, cx),
            on_font(&mono_font, |t, family| t.mono = family, window, cx),
            on_font(&reading_font, |t, family| t.reading = family, window, cx),
        ];
        Self {
            ui_font,
            mono_font,
            reading_font,
            account: cx.new(|cx| account::AccountForm::new(window, cx)),
            avatars: cx.new(|cx| avatars::AvatarForm::new(window, cx)),
            data: cx.new(data::DataPane::new),
            browser: cx.new(|cx| browser::BrowserForm::new(window, cx)),
            filters: cx.new(|cx| filters::FiltersPane::new(window, cx)),
            notice: None,
            _subscriptions: subscriptions,
        }
    }

    fn body(&mut self, tab: SettingsTab, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        match tab {
            SettingsTab::Appearance => div()
                .flex()
                .flex_col()
                .gap(px(28.))
                .child(div().child(controls::heading("Theme", p)).child(themes::gallery(self, cx)))
                .child(div().child(controls::heading("Typography", p)).child(fonts::typography(&self.ui_font, &self.mono_font, p, cx)))
                .child(reading::section(&self.reading_font, p, cx))
                .child(left_panel::section(p, cx))
                .into_any_element(),
            SettingsTab::Account => div()
                .flex()
                .flex_col()
                .gap(px(28.))
                .child(self.account.clone())
                .child(inbox::section(p, cx))
                .child(following::section(p, cx))
                .child(watching::section(p, cx))
                .child(digest::section(p, cx))
                .child(quiet::section(p, cx))
                .child(desktop::tray_section(p, cx))
                .into_any_element(),
            SettingsTab::Avatars => self.avatars.clone().into_any_element(),
            SettingsTab::Data => self.data.clone().into_any_element(),
            SettingsTab::Browser => self.browser.clone().into_any_element(),
            SettingsTab::Filters => self.filters.clone().into_any_element(),
            SettingsTab::Shortcuts => keys_tab::tab(p, cx),
            SettingsTab::About => about::page(p, cx),
        }
    }
}

/// Picking a family in `state` sets it with `set`.
fn on_font(state: &FontState, set: fn(&mut Typography, SharedString), window: &mut Window, cx: &mut Context<SettingsView>) -> Subscription {
    cx.subscribe_in(state, window, move |_, _, event: &SelectEvent<SearchableVec<FontItem>>, _, cx| {
        if let SelectEvent::Confirm(Some(family)) = event {
            let family = family.clone();
            update_typography(cx, |t| set(t, family));
        }
    })
}

pub(super) fn update_typography(cx: &mut App, change: impl FnOnce(&mut Typography)) {
    let mut next = Typography::get(cx).clone();
    change(&mut next);
    next.size = next.size.clamp(typography::MIN_SIZE, typography::MAX_SIZE);
    if &next != Typography::get(cx) {
        theme::set_typography(next, cx);
    }
}

/// The open tab's title and description.
fn title(tab: SettingsTab, p: &Palette) -> impl IntoElement {
    let (icon, label, about) = tabs::meta(tab);
    div().flex().items_center().gap(px(12.)).pb(px(18.)).child(glyph(icon, 22., p.ember)).child(
        div()
            .flex()
            .flex_col()
            .child(div().text_xl().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(label))
            .child(div().text_sm().text_color(p.muted).child(about)),
    )
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let tab = settings_tab::current(cx);
        let body = self.body(tab, &p, cx);
        div().size_full().flex().child(tabs::sidebar(tab, &p)).child(
            div()
                .id(SharedString::from(format!("settings-{tab:?}")))
                .flex_1()
                .min_w_0()
                .h_full()
                .overflow_y_scrollbar()
                .id(SharedString::from(format!("settings-scroll-{tab:?}")))
                .child(div().p(px(24.)).max_w(px(920.)).child(title(tab, &p)).child(body)),
        )
    }
}
