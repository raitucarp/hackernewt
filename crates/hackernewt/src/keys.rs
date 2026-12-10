//! App-wide actions and their shortcuts, following reader/IDE conventions.
//!
//! * Anywhere: Ctrl+P command palette · Ctrl+, settings · Ctrl+Shift+L
//!   dark/light · Ctrl+K search · Alt+← back · Ctrl+F find in a thread ·
//!   Ctrl+= / Ctrl+- / Ctrl+0 text size (Cmd on macOS).
//! * In the reading pane ("Reader" context, so typing in inputs is safe):
//!   j/k next/previous · Enter open · o open link · s save · r reading mode (threads) ·
//!   n/p next/previous page (in a thread: next/previous new comment) ·
//!   1–6 switch feed · 7 Rising · 8 Watching · / search · ? or F1 every
//!   shortcut · Backspace or Esc back.
//! * With vim-style keys on ("Vim" joins the reader's context): gg / G
//!   first / last · Ctrl+D / Ctrl+U five down / up · h back · l open ·
//!   / find in a thread (search elsewhere).

use gpui_kit::{App, KeyBinding, actions};
use hn_api::StoryList;

use crate::state::{AppState, Route};

actions!(
    hackernewt,
    [OpenSettings, OpenHistory, ToggleTheme, FocusSearch, FocusReader, GoBack, GoForward, OpenPalette, FindInThread, TextBigger, TextSmaller, TextReset, ToggleFocus]
);
actions!(
    reader,
    [
        SelectNext,
        SelectPrev,
        SelectFirst,
        SelectLast,
        OpenSelected,
        OpenLink,
        SaveSelected,
        ShowShortcuts,
        ToggleReader,
        ToggleReplies,
        NextPage,
        PrevPage,
        FeedTop,
        FeedNew,
        FeedBest,
        FeedAsk,
        FeedShow,
        FeedJobs,
        FeedRising,
        FeedWatching
    ]
);

actions!(vim, [VimSlash, HalfDown, HalfUp]);

pub const READER: &str = "Reader";

/// The reader's key context: with vim-style keys on, "Vim" joins it.
pub fn reader_context(cx: &App) -> &'static str {
    if crate::state::prefs::get(cx).vim_keys { "Reader Vim" } else { READER }
}

pub fn init(cx: &mut App) {
    let (settings, theme, search, back, palette, palette_alt, find) = if cfg!(target_os = "macos") {
        ("cmd-,", "cmd-shift-l", "cmd-k", "cmd-[", "cmd-p", "cmd-shift-p", "cmd-f")
    } else {
        ("ctrl-,", "ctrl-shift-l", "ctrl-k", "alt-left", "ctrl-p", "ctrl-shift-p", "ctrl-f")
    };
    let forward = if cfg!(target_os = "macos") { "cmd-]" } else { "alt-right" };
    let text = if cfg!(target_os = "macos") {
        ["cmd-=", "cmd-+", "cmd-shift-=", "cmd--", "cmd-0"]
    } else {
        ["ctrl-=", "ctrl-+", "ctrl-shift-=", "ctrl--", "ctrl-0"]
    };
    let r = Some(READER);
    cx.bind_keys([
        KeyBinding::new(settings, OpenSettings, None),
        KeyBinding::new(if cfg!(target_os = "macos") { "cmd-y" } else { "ctrl-h" }, OpenHistory, None),
        KeyBinding::new(theme, ToggleTheme, None),
        KeyBinding::new(search, FocusSearch, None),
        KeyBinding::new(back, GoBack, None),
        KeyBinding::new(forward, GoForward, None),
        KeyBinding::new(palette, OpenPalette, None),
        KeyBinding::new(palette_alt, OpenPalette, None),
        KeyBinding::new(find, FindInThread, None),
        KeyBinding::new(text[0], TextBigger, None),
        KeyBinding::new(text[1], TextBigger, None),
        KeyBinding::new(text[2], TextBigger, None),
        KeyBinding::new(text[3], TextSmaller, None),
        KeyBinding::new(text[4], TextReset, None),
        KeyBinding::new("f11", ToggleFocus, None),
        KeyBinding::new("z", ToggleFocus, r),
        KeyBinding::new("/", FocusSearch, r),
        KeyBinding::new("backspace", GoBack, r),
        KeyBinding::new("escape", GoBack, r),
        KeyBinding::new("j", SelectNext, r),
        KeyBinding::new("down", SelectNext, r),
        KeyBinding::new("k", SelectPrev, r),
        KeyBinding::new("up", SelectPrev, r),
        KeyBinding::new("home", SelectFirst, r),
        KeyBinding::new("end", SelectLast, r),
        KeyBinding::new("enter", OpenSelected, r),
        KeyBinding::new("o", OpenLink, r),
        KeyBinding::new("s", SaveSelected, r),
        KeyBinding::new("?", ShowShortcuts, r),
        KeyBinding::new("f1", ShowShortcuts, None),
        KeyBinding::new("r", ToggleReader, r),
        KeyBinding::new("c", ToggleReplies, r),
        KeyBinding::new("n", NextPage, r),
        KeyBinding::new("p", PrevPage, r),
        KeyBinding::new("1", FeedTop, r),
        KeyBinding::new("2", FeedNew, r),
        KeyBinding::new("3", FeedBest, r),
        KeyBinding::new("4", FeedAsk, r),
        KeyBinding::new("5", FeedShow, r),
        KeyBinding::new("6", FeedJobs, r),
        KeyBinding::new("7", FeedRising, r),
        KeyBinding::new("8", FeedWatching, r),
    ]);
    // Bound after the reading keys, so `/` and the rest win while "Vim" is on.
    let v = Some("Vim");
    cx.bind_keys([
        KeyBinding::new("g g", SelectFirst, v),
        KeyBinding::new("shift-g", SelectLast, v),
        KeyBinding::new("ctrl-d", HalfDown, v),
        KeyBinding::new("ctrl-u", HalfUp, v),
        KeyBinding::new("h", GoBack, v),
        KeyBinding::new("l", OpenSelected, v),
        KeyBinding::new("/", VimSlash, v),
    ]);
    crate::panels::center::split::init(cx);
    crate::panels::palette::init(cx);
    crate::panels::center::tabs::init(cx);
    cx.on_action(|_: &OpenSettings, cx| AppState::go(Route::Settings, cx));
    cx.on_action(|_: &OpenHistory, cx| AppState::go(Route::History, cx));
    cx.on_action(|_: &ToggleTheme, cx| crate::theme::toggle(cx));
    cx.on_action(|_: &GoBack, cx| AppState::nav(cx).update(cx, |nav, cx| nav.back(cx)));
    cx.on_action(|_: &GoForward, cx| AppState::nav(cx).update(cx, |nav, cx| nav.forward(cx)));
    let feed = |list: StoryList| move |cx: &mut App| AppState::go(Route::Feed(list), cx);
    let (top, new, best, ask, show, jobs) = (feed(StoryList::Top), feed(StoryList::New), feed(StoryList::Best), feed(StoryList::Ask), feed(StoryList::Show), feed(StoryList::Job));
    cx.on_action(move |_: &FeedTop, cx| top(cx));
    cx.on_action(move |_: &FeedNew, cx| new(cx));
    cx.on_action(move |_: &FeedBest, cx| best(cx));
    cx.on_action(move |_: &FeedAsk, cx| ask(cx));
    cx.on_action(move |_: &FeedShow, cx| show(cx));
    cx.on_action(move |_: &FeedJobs, cx| jobs(cx));
    cx.on_action(|_: &FeedRising, cx| AppState::go(Route::Rising, cx));
    cx.on_action(|_: &FeedWatching, cx| AppState::go(Route::Watching, cx));
}
