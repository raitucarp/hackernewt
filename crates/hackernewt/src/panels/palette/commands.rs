//! What the command palette can do, and the fixed part of its list: every
//! page, every settings tab and the app-wide actions.

use gpui_kit::App;
use hn_api::StoryList;

use crate::panels::center::tab_meta;
use crate::state::settings_tab::{self, SettingsTab};
use crate::state::{AppState, Route};
use crate::ui::icons::AppIcon;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Go(Route),
    Settings(SettingsTab),
    ToggleTheme,
    /// Text a pixel bigger (`Some(1)`), smaller (`Some(-1)`) or the default size.
    TextSize(Option<i32>),
    Back,
    Forward,
    /// Mark every loaded story in a feed as read.
    MarkRead(StoryList),
    /// Full-text search on Hacker News, in the title bar's search box.
    Search(String),
    /// Sign in as another account kept on this device.
    Switch(String),
    /// Anything else: a plain function to call.
    Run(Runner),
}

/// A named function for [`Command::Run`]; compared by name.
#[derive(Debug, Clone, Copy)]
pub struct Runner(pub &'static str, pub fn(&mut App));

impl PartialEq for Runner {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

/// What kind of thing a row is, shown as a tag on its right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Page,
    Setting,
    Action,
    Story,
    Person,
    Collection,
    Draft,
    /// A thread pinned to the left panel.
    Pinned,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Page => "Page",
            Kind::Setting => "Setting",
            Kind::Action => "Action",
            Kind::Story => "Story",
            Kind::Person => "Person",
            Kind::Collection => "Collection",
            Kind::Draft => "Draft",
            Kind::Pinned => "Pinned",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub title: String,
    /// Smaller text under the title; also searched.
    pub hint: String,
    pub icon: AppIcon,
    pub kind: Kind,
    /// Its keyboard shortcut, if it has one.
    pub keys: Option<&'static str>,
    pub command: Command,
}

impl Entry {
    pub fn new(title: impl Into<String>, hint: impl Into<String>, icon: AppIcon, kind: Kind, command: Command) -> Self {
        Self { title: title.into(), hint: hint.into(), icon, kind, keys: None, command }
    }

    fn keys(mut self, keys: &'static str) -> Self {
        self.keys = Some(keys);
        self
    }
}

const MAC: bool = cfg!(target_os = "macos");

/// Pages, settings tabs and actions; always available.
pub fn fixed(cx: &App) -> Vec<Entry> {
    let feed = |title: &str, hint: &str, icon, list, key| Entry::new(title, hint, icon, Kind::Page, Command::Go(Route::Feed(list))).keys(key);
    let page = |title: &str, hint: &str, icon, route| Entry::new(title, hint, icon, Kind::Page, Command::Go(route));
    let mut all = vec![
        feed("Top stories", "Trending on Hacker News now", AppIcon::NavTop, StoryList::Top, "1"),
        feed("New stories", "Fresh off the press", AppIcon::NavNew, StoryList::New, "2"),
        feed("Best stories", "All-time favourites", AppIcon::NavBest, StoryList::Best, "3"),
        feed("Ask HN", "Questions to the community", AppIcon::NavAsk, StoryList::Ask, "4"),
        feed("Show HN", "Things people made", AppIcon::NavShow, StoryList::Show, "5"),
        feed("Jobs", "Hiring posts", AppIcon::NavJobs, StoryList::Job, "6"),
        page("Rising", "Stories gaining points fastest", AppIcon::Trend, Route::Rising).keys("7"),
        page("Daily digest", "The day's top stories you haven't opened", AppIcon::News, Route::Digest),
        page("Past front pages", "Any day's front page, yesterday's first", AppIcon::Calendar, Route::Past(crate::panels::center::past::yesterday())),
        page("Who is hiring", "This month's job postings, with filters", AppIcon::Briefcase, Route::Hiring),
        page("Saved", "Your bookmarks and collections", AppIcon::Bookmark, Route::Saved(None)),
        page("Watching", "New comments on stories you watch", AppIcon::Eye, Route::Watching).keys("8"),
        page("History", "Stories you've read, latest first", AppIcon::Clock, Route::History).keys(if MAC { "⌘ Y" } else { "Ctrl H" }),
        page("Highlights", "Passages you kept, with your notes", AppIcon::Highlight, Route::Highlights),
        page("Inbox", "Replies to your posts", AppIcon::Inbox, Route::Inbox),
        page("Following", "New posts from people you follow", AppIcon::UserCheck, Route::Following),
        page("Live", "Stories and comments as they are posted", AppIcon::Pulse, Route::Live),
        page("Profile updates", "People whose profiles changed lately", AppIcon::Users, Route::Profiles),
        page("Submit a story", "Post a link, an Ask HN or a Show HN", AppIcon::Plus, Route::Submit),
        page("Settings", "Where you left them", AppIcon::Settings, Route::Settings).keys(if MAC { "⌘ ," } else { "Ctrl ," }),
    ];
    for tab in SettingsTab::ALL {
        let (icon, name, hint) = tab_meta(tab);
        all.push(Entry::new(format!("Settings: {name}"), hint, icon, Kind::Setting, Command::Settings(tab)));
    }
    let dark = crate::theme::is_dark(cx);
    all.push(
        Entry::new(
            if dark { "Switch to light theme" } else { "Switch to dark theme" },
            "Dark / light theme",
            if dark { AppIcon::Sun } else { AppIcon::Moon },
            Kind::Action,
            Command::ToggleTheme,
        )
        .keys(if MAC { "⌘ ⇧ L" } else { "Ctrl Shift L" }),
    );
    let size = crate::theme::typography::Typography::get(cx).size;
    let text = |title: &str, by: Option<i32>, icon, keys: [&'static str; 2]| {
        Entry::new(title, format!("Text size, now {size:.0} px"), icon, Kind::Action, Command::TextSize(by)).keys(if MAC { keys[0] } else { keys[1] })
    };
    all.push(text("Larger text", Some(1), AppIcon::Plus, ["⌘ =", "Ctrl ="]));
    all.push(text("Smaller text", Some(-1), AppIcon::Minus, ["⌘ -", "Ctrl -"]));
    all.push(text("Default text size", None, AppIcon::Type, ["⌘ 0", "Ctrl 0"]));
    if let Route::Feed(list) = AppState::nav(cx).read(cx).current().clone() {
        all.push(Entry::new(format!("Mark {} as read", list.label()), "Every story in this feed, for Hide read", AppIcon::Check, Kind::Action, Command::MarkRead(list)));
    }
    let split = crate::state::prefs::get(cx).split_view;
    let split_title = if split { "Turn split view off" } else { "Turn split view on" };
    let split_keys = if MAC { "⌘ \\" } else { "Ctrl \\" };
    let split = Command::Run(Runner("split", crate::panels::center::split::toggle));
    all.push(Entry::new(split_title, "Open threads beside the list", AppIcon::Split, Kind::Action, split).keys(split_keys));
    let paste = Command::Run(Runner("later-paste", crate::state::later_paste::paste));
    all.push(Entry::new("Read later from the clipboard", "Queue the Hacker News link you copied", AppIcon::Later, Kind::Action, paste).keys(if MAC { "⌘ V" } else { "Ctrl V" }));
    let focus = if crate::state::focus_mode::on(cx) { "Leave focus mode" } else { "Focus mode" };
    let run = Command::Run(Runner("focus", crate::state::focus_mode::toggle));
    all.push(Entry::new(focus, "Only the center column, no side panels", AppIcon::Focus, Kind::Action, run).keys("F11"));
    if crate::state::tabs::list(cx).len() > 1 {
        let tab = |title: &'static str, keys: &'static str, run: fn(&mut App)| {
            Entry::new(title, "Thread tabs", AppIcon::Thread, Kind::Action, Command::Run(Runner(title, run))).keys(keys)
        };
        all.push(tab("Next thread tab", "Ctrl Tab", |cx| crate::state::tabs::cycle(1, cx)));
        all.push(tab("Previous thread tab", "Ctrl Shift Tab", |cx| crate::state::tabs::cycle(-1, cx)));
        all.push(tab("Close this thread tab", if MAC { "⌘ W" } else { "Ctrl W" }, crate::state::tabs::close_current));
    }
    if AppState::nav(cx).read(cx).can_go_back() {
        all.push(Entry::new("Go back", "To the previous page", AppIcon::Back, Kind::Action, Command::Back).keys(if MAC { "⌘ [" } else { "Alt ←" }));
    }
    if AppState::nav(cx).read(cx).can_go_forward() {
        all.push(Entry::new("Go forward", "To the page you went back from", AppIcon::ChevronRight, Kind::Action, Command::Forward).keys(if MAC { "⌘ ]" } else { "Alt →" }));
    }
    all
}

/// Carry out `command`. A search is left to the caller, which owns the box.
pub fn run(command: &Command, cx: &mut App) {
    match command {
        Command::Go(route) => AppState::go(route.clone(), cx),
        Command::Settings(tab) => settings_tab::open(*tab, cx),
        Command::ToggleTheme => crate::theme::toggle(cx),
        Command::TextSize(by) => {
            crate::theme::typography::step(by.map(|by| by as f32), cx);
        }
        Command::Back => AppState::nav(cx).update(cx, |nav, cx| nav.back(cx)),
        Command::Forward => AppState::nav(cx).update(cx, |nav, cx| nav.forward(cx)),
        Command::MarkRead(list) => {
            let ids = AppState::hub(cx).store().list(*list).map(|s| s.value).unwrap_or_default();
            use crate::state::reading;
            // Each story's visit before, so Undo can put it back.
            let before: Vec<_> = ids.iter().map(|id| (*id, reading::mark(*id, cx))).collect();
            let marked = reading::mark_all(&ids, cx);
            let said = format!("Marked {marked} {} in {} as read", crate::util::format::noun(marked, "story", "stories"), list.label());
            if let Some(window) = cx.active_window() {
                let undo = move |_: &mut gpui_kit::Window, cx: &mut App| before.iter().for_each(|(id, mark)| reading::set(*id, *mark, cx));
                let _ = window.update(cx, |_, window, cx| crate::ui::undo::offer(said, undo, window, cx));
            }
        }
        Command::Run(Runner(_, run)) => run(cx),
        Command::Switch(name) => crate::state::account::accounts::switch(name, cx),
        Command::Search(_) => {}
    }
}
