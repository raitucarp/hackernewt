//! The Hacker News account. Signing in trades the password for the site's
//! session cookie, which is all that is kept (in the local cache). Votes
//! cast in this session are remembered so arrows stay lit.

use std::collections::HashSet;

use gpui_kit::{App, Global, SharedString, Task};
use hn_api::ItemId;
use hn_api::web::{HnWeb, Session, WebError};

use super::AppState;

const SESSION_KEY: &str = "hn_session";

#[derive(Default)]
pub struct Account {
    web: HnWeb,
    session: Option<Session>,
    voted: HashSet<ItemId>,
    pub busy: bool,
    pub status: Option<SharedString>,
}

impl Global for Account {}

pub fn init(cx: &mut App) {
    let session = AppState::hub(cx).store().setting::<String>(SESSION_KEY).and_then(Session::from_cookie);
    // Demo mode never talks to Hacker News, signed in or not.
    let web = if AppState::hub(cx).is_demo() { HnWeb::offline() } else { HnWeb::default() };
    cx.set_global(Account { web, session, ..Default::default() });
}

pub fn get(cx: &App) -> &Account {
    cx.global::<Account>()
}

pub fn user(cx: &App) -> Option<String> {
    get(cx).session.as_ref().map(|s| s.user().to_string())
}

pub fn voted(id: ItemId, cx: &App) -> bool {
    get(cx).voted.contains(&id)
}

fn save(session: Option<&Session>, cx: &mut App) {
    let cookie = session.map(|s| s.cookie().to_string()).unwrap_or_default();
    if let Err(err) = AppState::hub(cx).store().set_setting(SESSION_KEY, &cookie) {
        log::warn!("could not save the HN session: {err}");
    }
}

fn set_status(busy: bool, status: Option<String>, cx: &mut App) {
    let account = cx.global_mut::<Account>();
    account.busy = busy;
    account.status = status.map(Into::into);
    cx.refresh_windows();
}

/// Run a web call on the sync runtime, which owns the network stack.
fn run<T, F, C>(cx: &App, call: C) -> impl Future<Output = Result<T, WebError>> + use<T, F, C>
where
    C: FnOnce(HnWeb) -> F,
    T: Send + 'static,
    F: Future<Output = Result<T, WebError>> + Send + 'static,
{
    let task = AppState::hub(cx).spawn(call(get(cx).web.clone()));
    async move { task.await.unwrap_or(Err(WebError::Rejected("the request was cancelled".into()))) }
}

/// Sign in; the password is dropped as soon as the request is sent.
pub fn sign_in(acct: String, pw: String, cx: &mut App) {
    set_status(true, Some("Signing in…".into()), cx);
    let call = run(cx, move |web| async move { web.login(&acct, &pw).await });
    cx.spawn(async move |cx| {
        let result = call.await;
        cx.update(|cx| match result {
            Ok(session) => {
                save(Some(&session), cx);
                let name = session.user().to_string();
                cx.global_mut::<Account>().session = Some(session);
                set_status(false, Some(format!("Signed in as @{name}")), cx);
                super::inbox::check(cx);
            }
            Err(err) => set_status(false, Some(err.to_string()), cx),
        });
    })
    .detach();
}

/// Demo mode's `--as`: look signed in as `name`. Nothing is saved, and
/// the demo's client never reaches Hacker News.
pub fn set_demo_user(name: &str, cx: &mut App) {
    cx.global_mut::<Account>().session = Session::from_cookie(format!("{name}&demo"));
}

/// Forget the cookie on this device.
pub fn sign_out(cx: &mut App) {
    save(None, cx);
    let account = cx.global_mut::<Account>();
    account.session = None;
    account.voted.clear();
    set_status(false, Some("Signed out".into()), cx);
}

fn expired(err: &WebError, cx: &mut App) {
    if matches!(err, WebError::SignedOut) {
        sign_out(cx);
    }
}

/// Upvote, or take the vote back. The arrow flips at once and flips back
/// if Hacker News refuses.
pub fn toggle_vote(id: ItemId, cx: &mut App) {
    let Some(session) = get(cx).session.clone() else { return };
    let account = cx.global_mut::<Account>();
    let was = !account.voted.insert(id);
    if was {
        account.voted.remove(&id);
    }
    cx.refresh_windows();
    let call = run(cx, move |web| async move { web.toggle_vote(&session, id).await });
    cx.spawn(async move |cx| {
        let result = call.await;
        cx.update(|cx| {
            let voted = match &result {
                Ok(now) => *now,
                Err(err) => {
                    log::warn!("vote on {id} failed: {err}");
                    expired(err, cx);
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

/// Post a reply; resolves to an error message on failure.
pub fn reply(parent: ItemId, text: String, cx: &mut App) -> Task<Result<(), String>> {
    let Some(session) = get(cx).session.clone() else {
        return Task::ready(Err("Sign in to reply".into()));
    };
    let call = run(cx, move |web| async move { web.reply(&session, parent, &text).await });
    cx.spawn(async move |cx| {
        let result = call.await;
        cx.update(|cx| match result {
            Ok(()) => {
                // The API lags the website by a few seconds.
                let items = AppState::items(cx);
                items.update(cx, |store, cx| store.refresh(&[parent], cx));
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(std::time::Duration::from_secs(5)).await;
                    cx.update(|cx| items.update(cx, |store, cx| store.refresh(&[parent], cx)));
                })
                .detach();
                Ok(())
            }
            Err(err) => {
                expired(&err, cx);
                Err(err.to_string())
            }
        })
    })
}

/// Submit a checked story; resolves to what Hacker News did, or why not.
pub fn submit(ready: super::submit::Ready, cx: &mut App) -> Task<Result<super::submit::Outcome, String>> {
    use super::submit::Outcome;
    let Some(session) = get(cx).session.clone() else {
        return Task::ready(Err("Sign in to submit".into()));
    };
    let call = run(cx, move |web| async move { web.submit(&session, &ready.title, &ready.url, &ready.text).await });
    cx.spawn(async move |cx| {
        let result = call.await;
        cx.update(|cx| match result {
            Ok(hn_api::web::Submitted::Posted) => Ok(Outcome::Posted),
            Ok(hn_api::web::Submitted::Existing(id)) => Ok(Outcome::Existing(id)),
            Err(err) => {
                expired(&err, cx);
                Err(err.to_string())
            }
        })
    })
}
