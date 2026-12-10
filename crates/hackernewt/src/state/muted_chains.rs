//! Muted conversations: a comment you mute folds to one line on every visit
//! and every reply under it is hidden, until you show it (for this session)
//! or unmute it from its menu. Kept in the cache's settings.

use std::collections::BTreeSet;

use gpui_kit::{App, Global};
use hn_api::{Item, ItemId};

use super::AppState;

const KEY: &str = "muted_chains";
/// How far up a reply's parents are followed to find a muted one.
const DEPTH: usize = 64;

#[derive(Default)]
struct Muted(BTreeSet<ItemId>);

impl Global for Muted {}

pub fn init(cx: &mut App) {
    let muted: BTreeSet<ItemId> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Muted(muted));
}

pub fn is_muted(id: ItemId, cx: &App) -> bool {
    cx.try_global::<Muted>().is_some_and(|m| m.0.contains(&id))
}

/// Mute the conversation that starts at comment `id`, or unmute it; says
/// what happened.
pub fn toggle(id: ItemId, cx: &mut App) -> &'static str {
    let muted = &mut cx.default_global::<Muted>().0;
    let now = !muted.remove(&id) && muted.insert(id);
    let list = cx.global::<Muted>().0.clone();
    cx.refresh_windows();
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &list)
    {
        log::warn!("could not save muted conversations: {err}");
    }
    if now { "Conversation muted. It stays folded on every visit" } else { "Conversation unmuted" }
}

/// The muted conversations folded now: those not shown this session.
pub fn folded(cx: &App) -> BTreeSet<ItemId> {
    cx.try_global::<Muted>().map(|m| m.0.iter().copied().filter(|id| !super::filters::revealed(*id, cx)).collect()).unwrap_or_default()
}

/// The muted comment `item` sits under: itself, or its nearest muted
/// parent among those loaded.
pub fn root_of(item: &Item, cx: &App) -> Option<ItemId> {
    let muted = &cx.try_global::<Muted>()?.0;
    if muted.is_empty() || !item.is_comment() {
        return None;
    }
    let store = AppState::items(cx).read(cx);
    let (mut id, mut parent) = (item.id, item.parent);
    for _ in 0..DEPTH {
        if muted.contains(&id) {
            return Some(id);
        }
        let up = store.get(parent?)?;
        (id, parent) = (up.id, up.parent);
    }
    None
}

/// The demo's muted conversations: `"app": { "muted_chains": [id, …] }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(ids) = app.get("muted_chains").and_then(|v| serde_json::from_value::<BTreeSet<ItemId>>(v.clone()).ok()) else { return };
    cx.set_global(Muted(ids));
}
