//! The per-style "Parts" editor: loads the current style's options from its
//! DiceBear schema, previews every variant of a part as a small avatar, and
//! saves choices per style (see `avatar_parts_view` for the drawing).

use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{App, AppContext as _, Context, Entity, Subscription, Window};
use hn_api::avatar::AvatarSpec;
use hn_api::avatar_options::{OptValue, OptionDef};

use super::avatars::parse_colors;
use crate::state::{AppState, prefs};

/// Seed and size of the variant previews.
const THUMB_SEED: &str = "hackernewt";
const THUMB_PX: u32 = 96;

#[derive(Clone)]
pub enum Schema {
    Loading,
    Ready(Rc<Vec<OptionDef>>),
    Failed,
}

pub struct AvatarParts {
    schemas: HashMap<String, Schema>,
    /// The part being edited, per style.
    pub(super) part: HashMap<String, String>,
    thumbs: HashMap<String, Option<PathBuf>>,
    /// Colour fields, each with the subscription that saves it; dropping
    /// the pair (on reset) stops a late blur from writing the old value.
    colors: HashMap<(String, String), (Entity<InputState>, Subscription)>,
}

impl AvatarParts {
    pub fn new() -> Self {
        Self { schemas: HashMap::new(), part: HashMap::new(), thumbs: HashMap::new(), colors: HashMap::new() }
    }

    /// The style's options, loading them on first ask.
    pub(super) fn schema(&mut self, style: &str, cx: &mut Context<Self>) -> Schema {
        if let Some(hit) = self.schemas.get(style) {
            return hit.clone();
        }
        self.schemas.insert(style.to_string(), Schema::Loading);
        let task = AppState::hub(cx).avatar_options(style.to_string());
        let style = style.to_string();
        cx.spawn(async move |this, cx| {
            let schema = match task.await {
                Some(defs) => Schema::Ready(Rc::new(defs)),
                None => Schema::Failed,
            };
            let _ = this.update(cx, |this, cx| {
                this.schemas.insert(style, schema);
                cx.notify();
            });
        })
        .detach();
        Schema::Loading
    }

    /// Forget a failed load so the next render tries again.
    pub(super) fn retry(&mut self, style: &str) {
        self.schemas.remove(style);
    }

    /// Local preview image for `url`, downloading it on first ask.
    pub(super) fn thumb(&mut self, url: String, cx: &mut Context<Self>) -> Option<PathBuf> {
        if let Some(hit) = self.thumbs.get(&url) {
            return hit.clone();
        }
        self.thumbs.insert(url.clone(), None);
        let task = AppState::hub(cx).avatar_image(url.clone());
        cx.spawn(async move |this, cx| {
            let path = task.await;
            let _ = this.update(cx, |this, cx| {
                this.thumbs.insert(url, path);
                cx.notify();
            });
        })
        .detach();
        None
    }

    /// The text field for a colour option, created on first use.
    pub(super) fn color_input(&mut self, style: &str, key: &str, current: &[String], defaults: &[String], window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        let id = (style.to_string(), key.to_string());
        if let Some((input, _)) = self.colors.get(&id) {
            return input.clone();
        }
        let input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(defaults.join(", "));
            s.set_value(current.join(", "), window, cx);
            s
        });
        let (style, key) = id.clone();
        let sub = cx.subscribe_in(&input, window, move |_, input, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                let list = parse_colors(&input.read(cx).value());
                set(cx, &style, &key, (!list.is_empty()).then_some(OptValue::List(list)));
            }
        });
        self.colors.insert(id, (input.clone(), sub));
        input
    }

    /// Drop the colour fields of `style` (after a reset).
    pub(super) fn clear_inputs(&mut self, style: &str) {
        self.colors.retain(|(s, _), _| s != style);
    }
}

/// Set one option of `style`; `None` returns it to the style's default.
pub fn set(cx: &mut App, style: &str, key: &str, value: Option<OptValue>) {
    prefs::update(cx, |p| {
        let options = p.avatar.options.entry(style.to_string()).or_default();
        match value {
            Some(value) => options.insert(key.to_string(), value),
            None => options.remove(key),
        };
        if options.is_empty() {
            p.avatar.options.remove(style);
        }
    });
}

/// Allow or disallow one variant of a part. Allowing every variant (or
/// none) means "any".
pub fn toggle_variant(cx: &mut App, style: &str, key: &str, variant: &str, all: &[String]) {
    let mut list = match prefs::get(cx).avatar.options.get(style).and_then(|o| o.get(key)) {
        Some(OptValue::List(list)) => list.clone(),
        _ => Vec::new(),
    };
    match list.iter().position(|v| v == variant) {
        Some(ix) => {
            list.remove(ix);
        }
        None => list.push(variant.to_string()),
    }
    let any = list.is_empty() || list.len() == all.len();
    set(cx, style, key, (!any).then_some(OptValue::List(list)));
}

/// The current look with only `variant` allowed for `key` (and the part
/// forced on, when it is optional).
pub fn variant_url(spec: &AvatarSpec, key: &str, variant: &str, optional: bool) -> String {
    let mut spec = spec.clone();
    let options = spec.options.entry(spec.style.clone()).or_default();
    options.insert(key.to_string(), OptValue::List(vec![variant.to_string()]));
    if optional {
        options.insert(format!("{key}Probability"), OptValue::Number(100));
    }
    spec.url(THUMB_SEED, THUMB_PX)
}
