//! More than one Hacker News account: signing in while signed in keeps
//! the first account's session cookie beside the new one, and switching
//! swaps which one votes, replies and submits. As with one account, only
//! session cookies are kept, never passwords.

use gpui_kit::App;
use hn_api::web::Session;

use super::{Account, AppState, set_status};

const SAVED_KEY: &str = "hn_sessions";

/// The accounts kept besides the signed-in one.
pub(super) fn load(cx: &App) -> Vec<Session> {
    let cookies = AppState::hub(cx).store().setting::<Vec<String>>(SAVED_KEY).unwrap_or_default();
    cookies.into_iter().filter_map(Session::from_cookie).collect()
}

fn store(cx: &mut App) {
    let cookies: Vec<String> = cx.global::<Account>().saved.iter().map(|s| s.cookie().to_string()).collect();
    if AppState::hub(cx).is_demo() {
        return;
    }
    if let Err(err) = AppState::hub(cx).store().set_setting(SAVED_KEY, &cookies) {
        log::warn!("could not save the other HN sessions: {err}");
    }
}

/// The other accounts' names, in the order they were added.
pub fn others(cx: &App) -> Vec<String> {
    cx.global::<Account>().saved.iter().map(|s| s.user().to_string()).collect()
}

/// Whether the sign-in form is showing to add another account.
pub fn adding(cx: &App) -> bool {
    cx.global::<Account>().adding
}

pub fn set_adding(adding: bool, cx: &mut App) {
    let account = cx.global_mut::<Account>();
    account.adding = adding;
    account.status = None;
    cx.refresh_windows();
}

/// `session` signed in: the account that was signed in, if another one,
/// is kept to switch back to.
pub(super) fn signed_in(session: Session, cx: &mut App) {
    let account = cx.global_mut::<Account>();
    let name = session.user().to_string();
    account.saved.retain(|s| s.user() != name);
    if let Some(before) = account.session.replace(session).filter(|s| s.user() != name) {
        account.saved.push(before);
    }
    account.adding = false;
    store(cx);
}

/// Make `name` the signed-in account.
pub fn switch(name: &str, cx: &mut App) {
    let account = cx.global_mut::<Account>();
    let Some(at) = account.saved.iter().position(|s| s.user() == name) else { return };
    let next = account.saved.remove(at);
    if let Some(before) = account.session.replace(next) {
        account.saved.insert(at, before);
    }
    account.voted.clear();
    account.bumped.clear();
    account.adding = false;
    store(cx);
    let session = cx.global::<Account>().session.clone();
    super::save(session.as_ref(), cx);
    set_status(false, Some(format!("Switched to @{name}")), cx);
    crate::state::inbox::check(cx);
}

/// Forget a kept account on this device.
pub fn forget(name: &str, cx: &mut App) {
    cx.global_mut::<Account>().saved.retain(|s| s.user() != name);
    store(cx);
    set_status(false, Some(format!("Forgot @{name} on this device")), cx);
}

/// After signing out: the next kept account, if any, is signed in now.
pub(super) fn after_sign_out(gone: Option<String>, cx: &mut App) {
    let Some(next) = cx.global::<Account>().saved.first().map(|s| s.user().to_string()) else { return };
    switch(&next, cx);
    if let Some(gone) = gone {
        set_status(false, Some(format!("Signed out of @{gone}; now @{next}")), cx);
    }
}

/// Demo mode: other accounts to switch to (nothing is saved).
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(names) = app.get("other_accounts").and_then(|v| v.as_array()) else { return };
    let saved = names.iter().filter_map(|n| Session::from_cookie(format!("{}&demo", n.as_str()?)));
    cx.global_mut::<Account>().saved = saved.collect();
}
