//! Go-to keys: press G, then a letter, to open a page from wherever you are
//! reading (the "Reader" context, so typing in a field is safe). They sit
//! beside Vim-style `g g`, which keeps meaning "first".

use gpui_kit::{Action, App, KeyBinding, KeyBindingContextPredicate, actions};
use hn_api::StoryList;

use crate::keys::READER;
use crate::state::{AppState, Route};

actions!(goto, [GoTop, GoNew, GoBest, GoAsk, GoShow, GoJobs, GoRising, GoDigest, GoPast, GoSaved, GoLater, GoWatching, GoHistory, GoHighlights, GoInbox, GoFollowing]);

/// A page: the letter after G, what the shortcut sheet calls it, its
/// action and where it goes.
struct Page {
    letter: &'static str,
    label: &'static str,
    action: fn() -> Box<dyn Action>,
    route: fn() -> Route,
}

const fn page(letter: &'static str, label: &'static str, action: fn() -> Box<dyn Action>, route: fn() -> Route) -> Page {
    Page { letter, label, action, route }
}

fn yesterday() -> Route {
    let today = jiff::ZonedDateTime::now().date();
    Route::Past(today.checked_sub(jiff::Span::new().days(1)).unwrap_or(today))
}

const PAGES: [Page; 16] = [
    page("t", "Top stories", || Box::new(GoTop), || Route::Feed(StoryList::Top)),
    page("n", "New stories", || Box::new(GoNew), || Route::Feed(StoryList::New)),
    page("b", "Best stories", || Box::new(GoBest), || Route::Feed(StoryList::Best)),
    page("a", "Ask HN", || Box::new(GoAsk), || Route::Feed(StoryList::Ask)),
    page("o", "Show HN", || Box::new(GoShow), || Route::Feed(StoryList::Show)),
    page("j", "Jobs", || Box::new(GoJobs), || Route::Feed(StoryList::Job)),
    page("r", "Rising", || Box::new(GoRising), || Route::Rising),
    page("d", "Daily digest", || Box::new(GoDigest), || Route::Digest),
    page("y", "Yesterday's front page", || Box::new(GoPast), yesterday),
    page("s", "Saved", || Box::new(GoSaved), || Route::Saved(None)),
    page("q", "Read later", || Box::new(GoLater), || Route::Saved(Some(crate::state::read_later::ID.into()))),
    page("w", "Watching", || Box::new(GoWatching), || Route::Watching),
    page("h", "History", || Box::new(GoHistory), || Route::History),
    page("l", "Highlights", || Box::new(GoHighlights), || Route::Highlights),
    page("i", "Inbox", || Box::new(GoInbox), || Route::Inbox),
    page("f", "Following", || Box::new(GoFollowing), || Route::Following),
];

/// The page an action opens, by its name.
fn route_of(name: &str) -> Option<Route> {
    PAGES.iter().find(|p| (p.action)().name() == name).map(|p| (p.route)())
}

fn on<A: Action>(cx: &mut App) {
    cx.on_action(|action: &A, cx| {
        if let Some(route) = route_of(action.name()) {
            AppState::go(route, cx);
        }
    });
}

pub fn init(cx: &mut App) {
    let context = Some(std::rc::Rc::new(KeyBindingContextPredicate::parse(READER).expect("a valid context")));
    let bindings: Vec<KeyBinding> = PAGES
        .iter()
        .filter_map(|p| {
            KeyBinding::load(&format!("g {}", p.letter), (p.action)(), context.clone(), false, None, cx).inspect_err(|err| log::warn!("can't bind g {}: {err}", p.letter)).ok()
        })
        .collect();
    cx.bind_keys(bindings);
    on::<GoTop>(cx);
    on::<GoNew>(cx);
    on::<GoBest>(cx);
    on::<GoAsk>(cx);
    on::<GoShow>(cx);
    on::<GoJobs>(cx);
    on::<GoRising>(cx);
    on::<GoDigest>(cx);
    on::<GoPast>(cx);
    on::<GoSaved>(cx);
    on::<GoLater>(cx);
    on::<GoWatching>(cx);
    on::<GoHistory>(cx);
    on::<GoHighlights>(cx);
    on::<GoInbox>(cx);
    on::<GoFollowing>(cx);
}

/// The shortcut sheet's rows: G and the letter, then the page.
pub fn sheet_rows() -> Vec<(Vec<String>, &'static str)> {
    PAGES.iter().map(|p| (vec!["G".to_string(), p.letter.to_uppercase()], p.label)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_once_and_never_g() {
        let mut letters: Vec<&str> = PAGES.iter().map(|p| p.letter).collect();
        letters.sort_unstable();
        letters.dedup();
        assert_eq!(letters.len(), PAGES.len());
        assert!(!letters.contains(&"g"));
        assert_eq!(route_of(GoHighlights.name()), Some(Route::Highlights));
        assert_eq!(sheet_rows()[0], (vec!["G".to_string(), "T".to_string()], "Top stories"));
    }
}
