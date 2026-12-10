//! Upvotes. The arrow and the points change at once; if Hacker News
//! refuses, both flip back and a message says why, with a way to sign in
//! again when the session has expired.

use gpui_kit::App;
use hn_api::web::WebError;
use hn_api::{Item, ItemId};

use super::{Account, expired, get, run};

/// `item`'s points, counting a vote cast here until Hacker News's own
/// count changes (and so includes it).
pub fn score(item: &Item, cx: &App) -> i64 {
    match get(cx).bumped.get(&item.id) {
        Some(&(then, by)) if then == item.score => item.score + by,
        _ => item.score,
    }
}

/// Upvote `id`, or take the vote back.
pub fn toggle_vote(id: ItemId, cx: &mut App) {
    let Some(session) = get(cx).session.clone() else { return };
    let item = crate::state::AppState::items(cx).read(cx).get(id).cloned();
    let points = item.as_ref().map_or(0, |item| item.score);
    // A poll option's arrow is on its poll's page.
    let page = item.and_then(|item| item.poll).unwrap_or(id);
    let account = cx.global_mut::<Account>();
    let was = !account.voted.insert(id);
    if was {
        account.voted.remove(&id);
    }
    account.bumped.insert(id, (points, if was { -1 } else { 1 }));
    cx.refresh_windows();
    let call = run(cx, move |web| async move { web.toggle_vote_on(&session, id, page).await });
    cx.spawn(async move |cx| {
        let result = call.await;
        cx.update(|cx| {
            let voted = match &result {
                Ok(now) => *now,
                Err(err) => {
                    log::warn!("vote on {id} failed: {err}");
                    failed(err, cx);
                    expired(err, cx);
                    cx.global_mut::<Account>().bumped.remove(&id);
                    was
                }
            };
            let account = cx.global_mut::<Account>();
            if voted {
                account.voted.insert(id)
            } else {
                account.voted.remove(&id)
            };
            cx.refresh_windows();
        });
    })
    .detach();
}

/// Say why a vote didn't count, in the window in front.
fn failed(err: &WebError, cx: &mut App) {
    let signed_out = matches!(err, WebError::SignedOut);
    let message = if signed_out {
        "Your Hacker News session has expired. Sign in again to vote.".to_string()
    } else {
        format!("The vote didn't go through: {err}")
    };
    crate::ui::toast::show(message, signed_out.then_some(("Sign in", open_account as fn(&mut App))), cx);
}

fn open_account(cx: &mut App) {
    crate::state::settings_tab::open(crate::state::settings_tab::SettingsTab::Account, cx);
}
