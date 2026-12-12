//! The notifications that look at the clock: Read-by reminders, Catch up
//! in the morning, the highlights to revisit, reading progress and the
//! evening streak nudge. Started last, once everything they read is set.

use gpui_kit::App;

pub fn init(cx: &mut App) {
    super::read_by_alert::init(cx);
    super::catch_up_alert::init(cx);
    super::revisit_digest::init(cx);
    super::progress::init(cx);
    super::streak_nudge::init(cx);
    super::search_digest::init(cx);
}
