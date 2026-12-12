//! Quiet hours: between two hours of your day, system notifications wait.
//! When the quiet ends they arrive, or past a few, one notification says
//! how many came in meanwhile and clicking it brings HackerNewt forward.
//! In-app badges and counts keep working throughout; only the system
//! pop-ups are held.

use std::time::Duration;

use gpui_kit::{App, BorrowAppContext as _, Global, SystemNotification};

use super::prefs;

/// How often the end of quiet hours is checked for.
const EVERY: Duration = Duration::from_secs(60);

/// More held notifications than this arrive as one summary.
const MOST: usize = 3;
/// The summary's tag: clicking it only brings the window forward.
pub const SUMMARY: &str = "quiet";

/// Notifications held during quiet hours, each with what it's about.
#[derive(Default)]
struct Held(Vec<(SystemNotification, Kind)>);

/// What a notification is about, in the singular and the plural
/// (`("reply", "replies")`).
pub type Kind = (&'static str, &'static str);

impl Global for Held {}

pub fn init(cx: &mut App) {
    cx.set_global(Held::default());
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(EVERY).await;
            cx.update(release);
        }
    })
    .detach();
}

/// Whether `hour` (0–23) falls in quiet hours from `start` to `end`, which
/// may run past midnight (22 to 7).
pub fn within(hour: u8, (start, end): (u8, u8)) -> bool {
    match start.cmp(&end) {
        std::cmp::Ordering::Less => (start..end).contains(&hour),
        std::cmp::Ordering::Greater => hour >= start || hour < end,
        std::cmp::Ordering::Equal => false,
    }
}

/// Whether it's quiet hours now, on this computer's clock.
pub fn now(cx: &App) -> bool {
    prefs::get(cx).quiet_hours.is_some_and(|span| within(jiff::ZonedDateTime::now().hour() as u8, span))
}

/// Show `note` now, or hold it until quiet hours end.
pub fn show(note: SystemNotification, kind: Kind, cx: &mut App) {
    if super::thread_quiet::hushes(&note.tag, cx) {
        return log::info!("held back a notification about a quiet thread");
    }
    if now(cx) && cx.has_global::<Held>() {
        cx.update_global::<Held, _>(|held, _| held.0.push((note, kind)));
    } else {
        cx.show_system_notification(note);
    }
}

/// Once quiet hours are over, what was held: each note, or past a few,
/// one that counts them.
fn release(cx: &mut App) {
    if now(cx) || cx.try_global::<Held>().is_none_or(|h| h.0.is_empty()) {
        return;
    }
    let held = std::mem::take(&mut cx.global_mut::<Held>().0);
    if held.len() <= MOST {
        held.into_iter().for_each(|(note, _)| cx.show_system_notification(note));
        return;
    }
    let kinds: Vec<Kind> = held.iter().map(|(_, kind)| *kind).collect();
    cx.show_system_notification(SystemNotification {
        tag: SUMMARY.into(),
        title: format!("{} notifications while it was quiet", kinds.len()).into(),
        body: summary(&kinds).into(),
        actions: Vec::new(),
    });
}

/// "About replies and new posts": what the held notifications were about.
pub fn summary(held: &[Kind]) -> String {
    let mut topics: Vec<&str> = Vec::new();
    for (_, many) in held {
        if !topics.contains(many) {
            topics.push(many);
        }
    }
    match topics.split_last() {
        Some((last, [])) => format!("About {last}"),
        Some((last, rest)) => format!("About {} and {last}", rest.join(", ")),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_can_cross_midnight() {
        assert!(within(23, (22, 7)) && within(3, (22, 7)) && !within(7, (22, 7)) && !within(12, (22, 7)));
        assert!(within(13, (12, 14)) && !within(14, (12, 14)) && !within(5, (9, 9)));
    }

    #[test]
    fn summaries_count_each_kind() {
        let (reply, post) = (("reply", "replies"), ("new post", "new posts"));
        assert_eq!(summary(&[reply, reply, post, reply]), "About replies and new posts");
        assert_eq!(summary(&[post]), "About new posts");
    }
}
