//! The tray icon (the menu bar on macOS): its tooltip and menu say how many
//! replies are unread, how many new posts people you follow have made, and
//! how today's reading goal stands, when one is set.
//! Clicking it brings the window forward; the menu opens Inbox, Following,
//! starts Catch up on the watched threads with new comments, or quits.

use std::time::Duration;

use gpui_kit::{App, BorrowAppContext as _, Global};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use super::Signal;
use crate::state::{Route, catch_up, follows, inbox, reading_goal};

struct Tray {
    icon: Option<TrayIcon>,
    menu: Menu,
    replies: MenuItem,
    following: MenuItem,
    /// Catch up, greyed out when no watched thread has new comments.
    catch_up: MenuItem,
    /// Today's reading goal, greyed out: it only reports.
    goal: MenuItem,
    /// The tooltip last set, so it is only set again when it changes.
    shown: String,
}

impl Global for Tray {}

pub(super) fn init(tx: flume::Sender<Signal>, cx: &mut App) {
    let menu_tx = tx.clone();
    MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: MenuEvent| {
        let signal = match event.id.as_ref() {
            "replies" => Signal::Go(Route::Inbox),
            "following" => Signal::Go(Route::Following),
            "catch-up" => Signal::CatchUp,
            "quit" => Signal::Quit,
            _ => Signal::Show,
        };
        let _ = menu_tx.send(signal);
    })));
    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        let opens = match event {
            TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } => !cfg!(target_os = "macos"),
            TrayIconEvent::DoubleClick { .. } => true,
            _ => false,
        };
        if opens {
            let _ = tx.send(Signal::Show);
        }
    }));
    let replies = MenuItem::with_id("replies", "Inbox", true, None);
    let following = MenuItem::with_id("following", "Following", true, None);
    let catch_up = MenuItem::with_id("catch-up", catch_up::tray_label(0), false, None);
    let goal = MenuItem::with_id("goal", "Daily goal: off", false, None);
    let menu = Menu::new();
    let open = MenuItem::with_id("open", "Open HackerNewt", true, None);
    let quit = MenuItem::with_id("quit", "Quit HackerNewt", true, None);
    if let Err(err) = menu.append_items(&[&open, &PredefinedMenuItem::separator(), &replies, &following, &catch_up, &goal, &PredefinedMenuItem::separator(), &quit]) {
        log::warn!("could not build the tray menu: {err}");
    }
    cx.set_global(Tray { icon: None, menu, replies, following, catch_up, goal, shown: String::new() });
    sync(cx);
    cx.observe_global::<super::prefs::Desktop>(sync).detach();
    // The counts change as replies and posts arrive; a glance every few seconds is plenty.
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(Duration::from_secs(5)).await;
            cx.update(sync);
        }
    })
    .detach();
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// Show or hide the icon as the setting says, and bring its counts up to date.
fn sync(cx: &mut App) {
    let wanted = super::get(cx).tray;
    let (replies, posts) = (inbox::unread(cx), follows::unseen_count(cx));
    let tip = match (replies, posts) {
        (0, 0) => "HackerNewt: nothing new".to_string(),
        (r, 0) => format!("HackerNewt: {}", plural(r, "unread reply", "unread replies")),
        (0, f) => format!("HackerNewt: {} from people you follow", plural(f, "new post", "new posts")),
        (r, f) => format!("HackerNewt: {}, {} from people you follow", plural(r, "unread reply", "unread replies"), plural(f, "new post", "new posts")),
    };
    let goal = reading_goal::tray_now(cx);
    let catching = catch_up::waiting(cx);
    let tip = goal.as_ref().map_or(tip.clone(), |goal| {
        format!(
            "{tip}
{goal}"
        )
    });
    cx.update_global::<Tray, _>(|tray, _| {
        if !wanted {
            tray.icon = None;
            tray.shown.clear();
            return;
        }
        if tray.icon.is_none() {
            tray.icon = build(&tray.menu);
        }
        let key = format!("{tip}|{catching}");
        if tray.shown == key {
            return;
        }
        tray.replies.set_text(if replies == 0 {
            "Inbox: no unread replies".to_string()
        } else {
            format!("Inbox: {}", plural(replies, "unread reply", "unread replies"))
        });
        tray.catch_up.set_text(catch_up::tray_label(catching));
        tray.catch_up.set_enabled(catching > 0);
        tray.goal.set_text(goal.as_deref().unwrap_or("Daily goal: off (set one on History)"));
        tray.following.set_text(if posts == 0 {
            "Following: nothing new".to_string()
        } else {
            format!("Following: {}", plural(posts, "new post", "new posts"))
        });
        if let Some(icon) = &tray.icon {
            let _ = icon.set_tooltip(Some(&tip));
            // The menu bar has room for a count beside the icon.
            #[cfg(target_os = "macos")]
            icon.set_title((replies + posts > 0).then(|| (replies + posts).to_string()));
        }
        tray.shown = key;
    });
}

fn build(menu: &Menu) -> Option<TrayIcon> {
    let icon = app_icon()?;
    TrayIconBuilder::new()
        .with_id("hackernewt")
        .with_icon(icon)
        .with_tooltip("HackerNewt")
        .with_menu(Box::new(menu.clone()))
        // On macOS a click opens the menu, as menu bar items do; on Windows it opens the window.
        .with_menu_on_left_click(cfg!(target_os = "macos"))
        .build()
        .map_err(|err| log::warn!("could not show the tray icon: {err}"))
        .ok()
}

/// The app icon, from the executable's own resources.
#[cfg(windows)]
fn app_icon() -> Option<Icon> {
    Icon::from_resource(1, Some((32, 32))).map_err(|err| log::warn!("no tray icon image: {err}")).ok()
}

/// The app icon, decoded from the bundled PNG.
#[cfg(target_os = "macos")]
fn app_icon() -> Option<Icon> {
    const PNG: &[u8] = include_bytes!("../../assets/windows/hackernewt-256.png");
    let mut decoder = png::Decoder::new(std::io::Cursor::new(PNG));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().ok()?;
    let mut rgba = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut rgba).ok()?;
    rgba.truncate(frame.buffer_size());
    Icon::from_rgba(rgba, frame.width, frame.height).map_err(|err| log::warn!("no tray icon image: {err}")).ok()
}
